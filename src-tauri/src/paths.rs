use std::path::PathBuf;

/// Everything the launcher stores lives under one folder in the user's data dir.
pub struct Dirs {
    pub root: PathBuf,
}

impl Dirs {
    pub fn new() -> Result<Self, String> {
        dirs::data_dir()
            .map(|d| Dirs { root: d.join("ResurgenceClient") })
            .ok_or_else(|| "Could not find your user data folder".to_string())
    }
    pub fn libraries(&self) -> PathBuf { self.root.join("libraries") }
    pub fn assets(&self) -> PathBuf { self.root.join("assets") }
    pub fn versions(&self) -> PathBuf { self.root.join("versions") }
    pub fn natives(&self, version: &str) -> PathBuf { self.root.join("natives").join(version) }
    pub fn instance(&self, name: &str) -> PathBuf { self.root.join("instances").join(name) }
    pub fn instances(&self) -> PathBuf { self.root.join("instances") }
}
