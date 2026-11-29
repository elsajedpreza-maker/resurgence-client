use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct VersionManifest {
    pub versions: Vec<ManifestEntry>,
}
#[derive(Deserialize)]
pub struct ManifestEntry {
    pub id: String,
    pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Rule {
    pub action: String,
    pub os: Option<OsRule>,
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum OneOrMany {
    One(String),
    Many(Vec<String>),
}
#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Arg {
    Plain(String),
    Conditional { rules: Vec<Rule>, value: OneOrMany },
}
#[derive(Deserialize, Debug, Clone)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<Arg>,
    #[serde(default)]
    pub jvm: Vec<Arg>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct FileRef {
    pub url: String,
    pub sha1: String,
    #[serde(default)]
    pub size: Option<u64>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Artifact {
    pub path: String,
    pub url: String,
    pub sha1: String,
    #[serde(default)]
    pub size: Option<u64>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct LibDownloads {
    pub artifact: Option<Artifact>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Library {
    pub name: String,
    pub downloads: Option<LibDownloads>,
    pub rules: Option<Vec<Rule>>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Downloads {
    pub client: FileRef,
}
#[derive(Deserialize, Debug, Clone)]
pub struct AssetIndexRef {
    pub id: String,
    pub url: String,
    pub sha1: String,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VersionMeta {
    pub id: String,
    pub main_class: String,
    pub asset_index: AssetIndexRef,
    pub downloads: Downloads,
    pub libraries: Vec<Library>,
    pub arguments: Arguments,
    #[serde(rename = "type")]
    pub version_type: String,
}

#[derive(Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
}
#[derive(Deserialize)]
pub struct AssetObject {
    pub hash: String,
    #[serde(default)]
    pub size: Option<u64>,
}
