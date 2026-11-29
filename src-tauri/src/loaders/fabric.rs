use crate::minecraft::download::Job;
use serde::{de::DeserializeOwned, Deserialize};
use std::path::{Path, PathBuf};

pub struct LoaderProfile {
    pub main_class: String,
    pub jobs: Vec<Job>,
    pub classpath: Vec<PathBuf>,
    pub jvm: Vec<String>,
    pub game: Vec<String>,
}

#[derive(Deserialize)]
struct LoaderEntry {
    loader: LoaderVer,
}
#[derive(Deserialize)]
struct LoaderVer {
    version: String,
    stable: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    main_class: String,
    libraries: Vec<Lib>,
    #[serde(default)]
    arguments: Args,
}
#[derive(Deserialize)]
struct Lib {
    name: String,
    url: Option<String>,
    sha1: Option<String>,
}
#[derive(Deserialize, Default)]
struct Args {
    #[serde(default)]
    game: Vec<serde_json::Value>,
    #[serde(default)]
    jvm: Vec<serde_json::Value>,
}

/// "group:artifact:version[:classifier]" -> maven repository path.
pub fn maven_path(name: &str) -> Option<String> {
    let p: Vec<&str> = name.split(':').collect();
    if p.len() < 3 {
        return None;
    }
    let (g, a, v) = (p[0], p[1], p[2]);
    let file = if p.len() >= 4 { format!("{a}-{v}-{}.jar", p[3]) } else { format!("{a}-{v}.jar") };
    Some(format!("{}/{a}/{v}/{file}", g.replace('.', "/")))
}

async fn get_json<T: DeserializeOwned>(http: &reqwest::Client, url: &str) -> Result<T, String> {
    http.get(url)
        .send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())
}

fn strings(v: Vec<serde_json::Value>) -> Vec<String> {
    v.into_iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()
}

/// Latest stable Fabric loader profile for a Minecraft version (or a pinned loader version).
pub async fn profile(
    http: &reqwest::Client,
    libs_dir: &Path,
    mc: &str,
    wanted: Option<&str>,
) -> Result<LoaderProfile, String> {
    let version = match wanted {
        Some(v) => v.to_string(),
        None => {
            let list: Vec<LoaderEntry> =
                get_json(http, &format!("https://meta.fabricmc.net/v2/versions/loader/{mc}")).await?;
            list.into_iter()
                .find(|e| e.loader.stable)
                .map(|e| e.loader.version)
                .ok_or_else(|| format!("No Fabric loader is available for Minecraft {mc} yet"))?
        }
    };
    let prof: Profile = get_json(
        http,
        &format!("https://meta.fabricmc.net/v2/versions/loader/{mc}/{version}/profile/json"),
    )
    .await?;

    let mut jobs = Vec::new();
    let mut classpath = Vec::new();
    for lib in prof.libraries {
        let path = maven_path(&lib.name).ok_or_else(|| format!("Bad library name: {}", lib.name))?;
        let mut base = lib.url.unwrap_or_else(|| "https://repo1.maven.org/maven2/".to_string());
        if !base.ends_with('/') {
            base.push('/');
        }
        let dest = libs_dir.join(&path);
        jobs.push(Job { url: format!("{base}{path}"), dest: dest.clone(), sha1: lib.sha1 });
        classpath.push(dest);
    }
    Ok(LoaderProfile {
        main_class: prof.main_class,
        jobs,
        classpath,
        jvm: strings(prof.arguments.jvm),
        game: strings(prof.arguments.game),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_maven_paths() {
        assert_eq!(
            maven_path("net.fabricmc:fabric-loader:0.16.0").unwrap(),
            "net/fabricmc/fabric-loader/0.16.0/fabric-loader-0.16.0.jar"
        );
        assert_eq!(
            maven_path("org.ow2.asm:asm:9.7:sources").unwrap(),
            "org/ow2/asm/asm/9.7/asm-9.7-sources.jar"
        );
        assert!(maven_path("broken").is_none());
    }
}
