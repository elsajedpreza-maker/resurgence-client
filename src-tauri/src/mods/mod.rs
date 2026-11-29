pub mod curseforge;
pub mod modrinth;

use crate::minecraft::download::{ensure_file, fetch, Job};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ModHit {
    pub source: String,
    pub id: String,
    pub name: String,
    pub summary: String,
    pub author: String,
    pub icon_url: Option<String>,
    pub downloads: u64,
    pub url: Option<String>,
}

pub struct Resolved {
    pub filename: String,
    pub url: String,
    pub sha1: Option<String>,
    pub project_id: String,
    pub name: String,
    pub deps: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Meta {
    pub source: String,
    pub project_id: String,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledMod {
    pub file: String,
    pub enabled: bool,
    pub name: String,
    pub source: Option<String>,
}

pub fn mods_dir(game_dir: &Path) -> PathBuf {
    game_dir.join("mods")
}

pub fn load_meta(dir: &Path) -> HashMap<String, Meta> {
    fs::read_to_string(dir.join(".resurgence.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_meta(dir: &Path, meta: &HashMap<String, Meta>) -> Result<(), String> {
    let text = serde_json::to_string_pretty(meta).map_err(es)?;
    fs::write(dir.join(".resurgence.json"), text).map_err(es)
}

pub fn base_name(file: &str) -> &str {
    file.strip_suffix(".disabled").unwrap_or(file)
}

/// File names come from the network or the user: never allow paths or odd characters.
pub fn safe_filename(name: &str) -> Result<String, String> {
    let ok = !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.chars().any(|c| c.is_control())
        && (name.ends_with(".jar") || name.ends_with(".jar.disabled"));
    if ok {
        Ok(name.to_string())
    } else {
        Err(format!("Not a valid mod file name: {name}"))
    }
}

pub fn list(game_dir: &Path) -> Result<Vec<InstalledMod>, String> {
    let dir = mods_dir(game_dir);
    if !dir.exists() {
        return Ok(vec![]);
    }
    let meta = load_meta(&dir);
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(es)? {
        let entry = entry.map_err(es)?;
        let file = entry.file_name().to_string_lossy().into_owned();
        if !(file.ends_with(".jar") || file.ends_with(".jar.disabled")) {
            continue;
        }
        let base = base_name(&file).to_string();
        let m = meta.get(&base);
        out.push(InstalledMod {
            enabled: file.ends_with(".jar"),
            name: m
                .map(|m| m.name.clone())
                .unwrap_or_else(|| base.trim_end_matches(".jar").to_string()),
            source: m.map(|m| m.source.clone()),
            file,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

pub fn set_enabled(game_dir: &Path, file: &str, enabled: bool) -> Result<(), String> {
    let file = safe_filename(file)?;
    let dir = mods_dir(game_dir);
    let base = base_name(&file).to_string();
    let target = if enabled { base } else { format!("{base}.disabled") };
    if target != file {
        fs::rename(dir.join(&file), dir.join(target)).map_err(es)?;
    }
    Ok(())
}

pub fn remove(game_dir: &Path, file: &str) -> Result<(), String> {
    let file = safe_filename(file)?;
    let dir = mods_dir(game_dir);
    fs::remove_file(dir.join(&file)).map_err(es)?;
    let mut meta = load_meta(&dir);
    if meta.remove(base_name(&file)).is_some() {
        save_meta(&dir, &meta)?;
    }
    Ok(())
}

pub fn add_local(game_dir: &Path, src: &Path) -> Result<String, String> {
    let name = src
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "Invalid file".to_string())?;
    let name = safe_filename(&name)?;
    let dir = mods_dir(game_dir);
    fs::create_dir_all(&dir).map_err(es)?;
    fs::copy(src, dir.join(&name)).map_err(es)?;
    Ok(name)
}

pub async fn install_from_url(http: &reqwest::Client, game_dir: &Path, url: &str) -> Result<String, String> {
    if !url.starts_with("https://") {
        return Err("Only https links are allowed".into());
    }
    let path = url.split(|c| c == '?' || c == '#').next().unwrap_or(url);
    let name = path.rsplit('/').next().unwrap_or("");
    let name = safe_filename(name).map_err(|_| "The link must point directly to a .jar file".to_string())?;
    let bytes = fetch(http, url).await?;
    if !bytes.starts_with(b"PK") {
        return Err("That file is not a valid mod (.jar)".into());
    }
    let dir = mods_dir(game_dir);
    fs::create_dir_all(&dir).map_err(es)?;
    fs::write(dir.join(&name), &bytes).map_err(es)?;
    Ok(name)
}

async fn resolve(
    http: &reqwest::Client,
    source: &str,
    key: Option<&str>,
    id: &str,
    mc: &str,
    loader: &str,
) -> Result<Resolved, String> {
    match source {
        "modrinth" => modrinth::resolve(http, id, mc, loader).await,
        "curseforge" => {
            let key = key.ok_or("Add your CurseForge API key first")?;
            curseforge::resolve(http, key, id, mc, loader).await
        }
        _ => Err(format!("Unknown source: {source}")),
    }
}

fn is_installed(dir: &Path, source: &str, project_id: &str) -> bool {
    load_meta(dir).iter().any(|(file, m)| {
        m.source == source
            && m.project_id == project_id
            && (dir.join(file).exists() || dir.join(format!("{file}.disabled")).exists())
    })
}

async fn install_resolved(
    http: &reqwest::Client,
    dir: &Path,
    source: &str,
    r: &Resolved,
) -> Result<(), String> {
    let name = safe_filename(&r.filename)?;
    ensure_file(http, &Job { url: r.url.clone(), dest: dir.join(&name), sha1: r.sha1.clone() }).await?;
    let mut meta = load_meta(dir);
    meta.insert(
        name,
        Meta { source: source.to_string(), project_id: r.project_id.clone(), name: r.name.clone() },
    );
    save_meta(dir, &meta)
}

/// Installs a mod plus its required dependencies (from the same source). Returns installed names.
pub async fn install(
    http: &reqwest::Client,
    game_dir: &Path,
    source: &str,
    id: &str,
    mc: &str,
    loader: &str,
    key: Option<&str>,
) -> Result<Vec<String>, String> {
    let dir = mods_dir(game_dir);
    fs::create_dir_all(&dir).map_err(es)?;
    let mut queue = vec![id.to_string()];
    let mut seen = HashSet::new();
    let mut plan: Vec<Resolved> = Vec::new();
    while let Some(pid) = queue.pop() {
        if !seen.insert(pid.clone()) {
            continue;
        }
        if seen.len() > 25 {
            return Err("This mod pulls in too many dependencies".into());
        }
        if pid != id && is_installed(&dir, source, &pid) {
            continue;
        }
        let r = resolve(http, source, key, &pid, mc, loader).await?;
        queue.extend(r.deps.iter().cloned());
        plan.push(r);
    }
    let mut names = Vec::new();
    for r in plan.iter().rev() {
        install_resolved(http, &dir, source, r).await?;
        names.push(r.name.clone());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_file_names() {
        assert!(safe_filename("sodium-0.6.jar").is_ok());
        assert!(safe_filename("../evil.jar").is_err());
        assert!(safe_filename("a/b.jar").is_err());
        assert!(safe_filename("a\\b.jar").is_err());
        assert!(safe_filename("tool.exe").is_err());
        assert!(safe_filename("").is_err());
    }

    #[test]
    fn disabled_suffix_roundtrip() {
        assert_eq!(base_name("x.jar.disabled"), "x.jar");
        assert_eq!(base_name("x.jar"), "x.jar");
    }
}
