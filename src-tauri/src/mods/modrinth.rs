use super::{ModHit, Resolved};
use serde::de::DeserializeOwned;
use serde::Deserialize;

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

async fn get<T: DeserializeOwned>(
    http: &reqwest::Client,
    url: &str,
    query: &[(&str, &str)],
) -> Result<T, String> {
    http.get(url)
        .query(query)
        .send().await.map_err(es)?
        .error_for_status().map_err(es)?
        .json().await.map_err(es)
}

#[derive(Deserialize)]
struct SearchResp {
    hits: Vec<Hit>,
}
#[derive(Deserialize)]
struct Hit {
    project_id: String,
    slug: String,
    title: String,
    description: String,
    author: String,
    icon_url: Option<String>,
    downloads: u64,
}

pub async fn search(http: &reqwest::Client, query: &str, mc: &str, loader: &str) -> Result<Vec<ModHit>, String> {
    let facets = serde_json::json!([["project_type:mod"], [format!("versions:{mc}")], [format!("categories:{loader}")]])
        .to_string();
    // No query: show the most downloaded mods first.
    let index = if query.trim().is_empty() { "downloads" } else { "relevance" };
    let resp: SearchResp = get(
        http,
        "https://api.modrinth.com/v2/search",
        &[("query", query), ("facets", facets.as_str()), ("index", index), ("limit", "20")],
    )
    .await?;
    Ok(resp
        .hits
        .into_iter()
        .map(|h| ModHit {
            source: "modrinth".into(),
            id: h.project_id,
            name: h.title,
            summary: h.description,
            author: h.author,
            icon_url: h.icon_url,
            downloads: h.downloads,
            url: Some(format!("https://modrinth.com/mod/{}", h.slug)),
        })
        .collect())
}

#[derive(Deserialize)]
struct Version {
    version_type: String,
    files: Vec<File>,
    dependencies: Vec<Dep>,
}
#[derive(Deserialize)]
struct File {
    url: String,
    filename: String,
    primary: bool,
    hashes: Hashes,
}
#[derive(Deserialize)]
struct Hashes {
    sha1: Option<String>,
}
#[derive(Deserialize)]
struct Dep {
    project_id: Option<String>,
    dependency_type: String,
}
#[derive(Deserialize)]
struct Project {
    title: String,
}

pub async fn resolve(http: &reqwest::Client, id: &str, mc: &str, loader: &str) -> Result<Resolved, String> {
    let games = serde_json::json!([mc]).to_string();
    let loaders = serde_json::json!([loader]).to_string();
    let versions: Vec<Version> = get(
        http,
        &format!("https://api.modrinth.com/v2/project/{id}/version"),
        &[("game_versions", games.as_str()), ("loaders", loaders.as_str())],
    )
    .await?;
    let v = versions
        .iter()
        .find(|v| v.version_type == "release")
        .or(versions.first())
        .ok_or_else(|| format!("No version of this mod for Minecraft {mc} ({loader})"))?;
    let f = v
        .files
        .iter()
        .find(|f| f.primary)
        .or(v.files.first())
        .ok_or("This version has no files")?;
    let project: Project = get(http, &format!("https://api.modrinth.com/v2/project/{id}"), &[]).await?;
    Ok(Resolved {
        filename: f.filename.clone(),
        url: f.url.clone(),
        sha1: f.hashes.sha1.clone(),
        project_id: id.to_string(),
        name: project.title,
        deps: v
            .dependencies
            .iter()
            .filter(|d| d.dependency_type == "required")
            .filter_map(|d| d.project_id.clone())
            .collect(),
    })
}

// ---- resource packs ----------------------------------------------------------------

pub async fn search_packs(http: &reqwest::Client, query: &str, mc: &str) -> Result<Vec<ModHit>, String> {
    let facets = serde_json::json!([["project_type:resourcepack"], [format!("versions:{mc}")]]).to_string();
    let index = if query.trim().is_empty() { "downloads" } else { "relevance" };
    let resp: SearchResp = get(
        http,
        "https://api.modrinth.com/v2/search",
        &[("query", query), ("facets", facets.as_str()), ("index", index), ("limit", "20")],
    )
    .await?;
    Ok(resp
        .hits
        .into_iter()
        .map(|h| ModHit {
            source: "modrinth".into(),
            id: h.project_id,
            name: h.title,
            summary: h.description,
            author: h.author,
            icon_url: h.icon_url,
            downloads: h.downloads,
            url: Some(format!("https://modrinth.com/resourcepack/{}", h.slug)),
        })
        .collect())
}

pub async fn resolve_pack(http: &reqwest::Client, id: &str, mc: &str) -> Result<Resolved, String> {
    let games = serde_json::json!([mc]).to_string();
    let versions: Vec<Version> = get(
        http,
        &format!("https://api.modrinth.com/v2/project/{id}/version"),
        &[("game_versions", games.as_str())],
    )
    .await?;
    let v = versions
        .iter()
        .find(|v| v.version_type == "release")
        .or(versions.first())
        .ok_or_else(|| format!("No version of this pack for Minecraft {mc}"))?;
    let f = v
        .files
        .iter()
        .find(|f| f.primary)
        .or(v.files.first())
        .ok_or("This version has no files")?;
    let project: Project = get(http, &format!("https://api.modrinth.com/v2/project/{id}"), &[]).await?;
    Ok(Resolved {
        filename: f.filename.clone(),
        url: f.url.clone(),
        sha1: f.hashes.sha1.clone(),
        project_id: id.to_string(),
        name: project.title,
        deps: vec![],
    })
}
