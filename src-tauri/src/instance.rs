use serde::{Deserialize, Serialize};
use std::path::Path;

fn default_ram() -> u32 {
    6000
}

fn default_name() -> String {
    "Default".to_string()
}

/// Launch settings. The launcher keeps one set of defaults; an instance either follows
/// them (settings == None) or carries its own copy.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstanceSettings {
    #[serde(default = "default_ram")]
    pub ram_mb: u32,
    /// Empty = find Java automatically.
    #[serde(default)]
    pub java_path: String,
    #[serde(default)]
    pub jvm_args: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub fullscreen: bool,
    #[serde(default)]
    pub game_args: String,
}

impl Default for InstanceSettings {
    fn default() -> Self {
        Self {
            ram_mb: default_ram(),
            java_path: String::new(),
            jvm_args: String::new(),
            width: None,
            height: None,
            fullscreen: false,
            game_args: String::new(),
        }
    }
}

impl InstanceSettings {
    /// Clamps numbers and rejects odd text, so saved settings are always safe to use.
    pub fn sanitized(mut self) -> Result<Self, String> {
        self.ram_mb = self.ram_mb.clamp(1024, 32768);
        for (label, v) in [
            ("Java path", &self.java_path),
            ("JVM arguments", &self.jvm_args),
            ("Launch arguments", &self.game_args),
        ] {
            if v.len() > 2000 || v.chars().any(|c| c.is_control()) {
                return Err(format!("{label} contain invalid characters."));
            }
        }
        for v in [&mut self.width, &mut self.height] {
            if let Some(x) = v {
                *x = (*x).clamp(320, 7680);
            }
        }
        self.java_path = self.java_path.trim().to_string();
        self.jvm_args = self.jvm_args.trim().to_string();
        self.game_args = self.game_args.trim().to_string();
        Ok(self)
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct InstanceConfig {
    /// Display name shown in the launcher.
    #[serde(default = "default_name")]
    pub name: String,
    /// "vanilla" or "fabric" for now.
    pub loader: String,
    #[serde(default)]
    pub loader_version: Option<String>,
    /// None = follow the launcher's default settings.
    #[serde(default)]
    pub settings: Option<InstanceSettings>,
}

impl Default for InstanceConfig {
    fn default() -> Self {
        Self { name: default_name(), loader: "vanilla".into(), loader_version: None, settings: None }
    }
}

pub fn effective(cfg: &InstanceConfig, defaults: &InstanceSettings) -> InstanceSettings {
    cfg.settings.clone().unwrap_or_else(|| defaults.clone())
}

pub fn load(dir: &Path) -> InstanceConfig {
    std::fs::read_to_string(dir.join("instance.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(dir: &Path, cfg: &InstanceConfig) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("instance.json"), text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_validates() {
        let s = InstanceSettings { ram_mb: 10, width: Some(5), ..Default::default() }.sanitized().unwrap();
        assert_eq!(s.ram_mb, 1024);
        assert_eq!(s.width, Some(320));
        let bad = InstanceSettings { jvm_args: "-Xss1M\n-evil".into(), ..Default::default() };
        assert!(bad.sanitized().is_err());
    }

    #[test]
    fn instance_follows_defaults_until_customized() {
        let defaults = InstanceSettings { ram_mb: 6144, ..Default::default() };
        let mut cfg = InstanceConfig::default();
        assert_eq!(effective(&cfg, &defaults).ram_mb, 6144);
        cfg.settings = Some(InstanceSettings { ram_mb: 2048, ..Default::default() });
        assert_eq!(effective(&cfg, &defaults).ram_mb, 2048);
    }
}
