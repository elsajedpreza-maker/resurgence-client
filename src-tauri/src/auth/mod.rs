//! Microsoft sign-in (device code flow) -> Xbox Live -> XSTS -> Minecraft services.
//!
//! The launcher never sees a password. Only a renewable refresh token is kept, in the
//! operating system's credential store (split in chunks: Windows limits entry size).

use crate::paths::Dirs;
use crate::settings;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const SCOPE: &str = "XboxLive.signin offline_access";
const MS_BASE: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0";
const KEY_SERVICE: &str = "ResurgenceClient";
const CHUNK: usize = 1000;

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Default)]
pub struct LoginCancel(pub AtomicBool);

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub uuid: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Store {
    #[serde(default)]
    accounts: Vec<Account>,
    #[serde(default)]
    active: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountList {
    pub accounts: Vec<Account>,
    pub active: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCode {
    pub user_code: String,
    pub verification_uri: String,
    pub device_code: String,
    pub expires_in: u64,
    pub interval: u64,
}

pub struct Session {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
}

// ---- account list (no secrets) -----------------------------------------------------

fn store_path() -> Result<PathBuf, String> {
    Ok(Dirs::new()?.root.join("accounts.json"))
}

fn load_store() -> Store {
    store_path()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_store(s: &Store) -> Result<(), String> {
    let p = store_path()?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(es)?;
    }
    std::fs::write(p, serde_json::to_string_pretty(s).map_err(es)?).map_err(es)
}

pub fn list() -> AccountList {
    let s = load_store();
    AccountList { accounts: s.accounts, active: s.active }
}

pub fn set_active(uuid: &str) -> Result<(), String> {
    let mut s = load_store();
    if !s.accounts.iter().any(|a| a.uuid == uuid) {
        return Err("Unknown account".to_string());
    }
    s.active = Some(uuid.to_string());
    save_store(&s)
}

pub fn remove(uuid: &str) -> Result<(), String> {
    let mut s = load_store();
    s.accounts.retain(|a| a.uuid != uuid);
    if s.active.as_deref() == Some(uuid) {
        s.active = s.accounts.first().map(|a| a.uuid.clone());
    }
    delete_secret(uuid);
    save_store(&s)
}

// ---- refresh token in the OS credential store ---------------------------------------

fn entry(uuid: &str, i: usize) -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEY_SERVICE, &format!("{uuid}#{i}")).map_err(es)
}

fn delete_secret(uuid: &str) {
    let mut i = 0;
    loop {
        match entry(uuid, i) {
            Ok(e) => {
                if e.delete_credential().is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
        i += 1;
    }
}

fn set_secret(uuid: &str, secret: &str) -> Result<(), String> {
    delete_secret(uuid);
    for (i, chunk) in secret.as_bytes().chunks(CHUNK).enumerate() {
        let part = std::str::from_utf8(chunk).map_err(es)?;
        entry(uuid, i)?.set_password(part).map_err(es)?;
    }
    Ok(())
}

fn get_secret(uuid: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut i = 0;
    loop {
        match entry(uuid, i)?.get_password() {
            Ok(part) => {
                out.push_str(&part);
                i += 1;
            }
            Err(keyring::Error::NoEntry) => break,
            Err(e) => return Err(es(e)),
        }
    }
    if out.is_empty() {
        Err("No saved sign-in for this account. Add it again.".to_string())
    } else {
        Ok(out)
    }
}

// ---- protocol helpers ----------------------------------------------------------------

fn field(v: &Value, k: &str) -> Result<String, String> {
    v.get(k)
        .and_then(|x| x.as_str())
        .map(|x| x.to_string())
        .ok_or_else(|| format!("Unexpected response (missing {k})"))
}

fn client_id() -> Result<String, String> {
    settings::load(&Dirs::new()?.root)
        .ms_client_id
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Add your Microsoft application ID first".to_string())
}

async fn post_json(http: &reqwest::Client, url: &str, body: &Value) -> Result<Value, String> {
    http.post(url)
        .header("Accept", "application/json")
        .json(body)
        .send().await.map_err(es)?
        .json().await.map_err(es)
}

fn xsts_message(code: u64) -> String {
    match code {
        2148916233 => "This Microsoft account has no Xbox profile. Sign in once at xbox.com to create it, then try again.".to_string(),
        2148916235 => "Xbox Live is not available in your country.".to_string(),
        2148916236 | 2148916237 => "This account needs adult verification on Xbox.".to_string(),
        2148916238 => "This is a child account. An adult must add it to a Microsoft family first.".to_string(),
        other => format!("Xbox sign-in failed (error {other})."),
    }
}

/// Microsoft access token -> Minecraft access token + profile (uuid, name).
async fn mc_session(http: &reqwest::Client, ms_access: &str) -> Result<(String, String, String), String> {
    let xbl = post_json(
        http,
        "https://user.auth.xboxlive.com/user/authenticate",
        &json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("d={ms_access}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }),
    )
    .await?;
    let xbl_token = field(&xbl, "Token")?;
    let uhs = xbl["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or("Xbox response is missing the user hash")?
        .to_string();

    let xsts = post_json(
        http,
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        &json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }),
    )
    .await?;
    if let Some(code) = xsts.get("XErr").and_then(|x| x.as_u64()) {
        return Err(xsts_message(code));
    }
    let xsts_token = field(&xsts, "Token")?;

    let login = post_json(
        http,
        "https://api.minecraftservices.com/authentication/login_with_xbox",
        &json!({ "identityToken": format!("XBL3.0 x={uhs};{xsts_token}") }),
    )
    .await?;
    let mc_token = match login.get("access_token").and_then(|x| x.as_str()) {
        Some(t) => t.to_string(),
        None => {
            let msg = login.get("errorMessage").and_then(|x| x.as_str()).unwrap_or("unknown error");
            return Err(if msg.contains("Invalid app registration") {
                "Mojang has not approved this application ID yet (request it at aka.ms/mce-reviewappid).".to_string()
            } else {
                format!("Minecraft sign-in failed: {msg}")
            });
        }
    };

    let resp = http
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&mc_token)
        .send().await.map_err(es)?;
    if resp.status().as_u16() == 404 {
        return Err("This Microsoft account doesn't own Minecraft: Java Edition.".to_string());
    }
    let profile: Value = resp.json().await.map_err(es)?;
    Ok((mc_token, field(&profile, "id")?, field(&profile, "name")?))
}

// ---- sign-in flow ----------------------------------------------------------------------

pub async fn begin(http: &reqwest::Client) -> Result<DeviceCode, String> {
    let cid = client_id()?;
    let v: Value = http
        .post(format!("{MS_BASE}/devicecode"))
        .form(&[("client_id", cid.as_str()), ("scope", SCOPE)])
        .send().await.map_err(es)?
        .json().await.map_err(es)?;
    if let Some(err) = v.get("error_description").and_then(|x| x.as_str()) {
        return Err(format!("Microsoft: {err}"));
    }
    Ok(DeviceCode {
        user_code: field(&v, "user_code")?,
        verification_uri: field(&v, "verification_uri")?,
        device_code: field(&v, "device_code")?,
        expires_in: v["expires_in"].as_u64().unwrap_or(900),
        interval: v["interval"].as_u64().unwrap_or(5),
    })
}

pub async fn finish(
    http: &reqwest::Client,
    cancel: &LoginCancel,
    device_code: String,
    expires_in: u64,
    interval: u64,
) -> Result<Account, String> {
    let cid = client_id()?;
    cancel.0.store(false, Ordering::SeqCst);
    let mut wait = interval.max(1);
    let deadline = Instant::now() + Duration::from_secs(expires_in);
    loop {
        tokio::time::sleep(Duration::from_secs(wait)).await;
        if cancel.0.load(Ordering::SeqCst) {
            return Err("Sign-in cancelled".to_string());
        }
        if Instant::now() > deadline {
            return Err("The code expired. Try again.".to_string());
        }
        let v: Value = http
            .post(format!("{MS_BASE}/token"))
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", cid.as_str()),
                ("device_code", device_code.as_str()),
            ])
            .send().await.map_err(es)?
            .json().await.map_err(es)?;
        if let Some(access) = v.get("access_token").and_then(|x| x.as_str()) {
            let refresh = field(&v, "refresh_token")?;
            return complete(http, access, &refresh).await;
        }
        match v.get("error").and_then(|x| x.as_str()) {
            Some("authorization_pending") => {}
            Some("slow_down") => wait += 5,
            Some("authorization_declined") => return Err("Sign-in was declined".to_string()),
            Some("expired_token") => return Err("The code expired. Try again.".to_string()),
            Some(other) => return Err(format!("Microsoft error: {other}")),
            None => return Err("Unexpected response from Microsoft".to_string()),
        }
    }
}

async fn complete(http: &reqwest::Client, ms_access: &str, ms_refresh: &str) -> Result<Account, String> {
    let (_mc, uuid, name) = mc_session(http, ms_access).await?;
    set_secret(&uuid, ms_refresh)?;
    let mut store = load_store();
    store.accounts.retain(|a| a.uuid != uuid);
    let account = Account { uuid: uuid.clone(), name };
    store.accounts.push(account.clone());
    store.active = Some(uuid);
    save_store(&store)?;
    Ok(account)
}

/// A fresh Minecraft session for the active account, or None when nobody is signed in.
pub async fn active_session(http: &reqwest::Client) -> Result<Option<Session>, String> {
    let store = load_store();
    let Some(uuid) = store.active.clone() else {
        return Ok(None);
    };
    if !store.accounts.iter().any(|a| a.uuid == uuid) {
        return Ok(None);
    }
    let refresh = get_secret(&uuid)?;
    let cid = client_id()?;
    let v: Value = http
        .post(format!("{MS_BASE}/token"))
        .form(&[
            ("grant_type", "refresh_token"),
            ("client_id", cid.as_str()),
            ("refresh_token", refresh.as_str()),
            ("scope", SCOPE),
        ])
        .send().await.map_err(es)?
        .json().await.map_err(es)?;
    let access = v
        .get("access_token")
        .and_then(|x| x.as_str())
        .ok_or("Your sign-in expired. Open Accounts and add the account again.")?
        .to_string();
    let new_refresh = v
        .get("refresh_token")
        .and_then(|x| x.as_str())
        .unwrap_or(refresh.as_str())
        .to_string();
    let (token, id, name) = mc_session(http, &access).await?;
    set_secret(&uuid, &new_refresh)?;
    Ok(Some(Session { name, uuid: id, access_token: token }))
}
