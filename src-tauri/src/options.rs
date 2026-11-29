//! The game's own settings live in `options.txt` (lines of `key:value`).
//! The launcher keeps default values and writes them when an instance has no options file yet,
//! so later in-game changes are never overwritten. "Apply to existing" is an explicit action.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Keys and values end up in a text file: keep them to one safe line each.
pub fn validate(map: &BTreeMap<String, String>) -> Result<(), String> {
    if map.len() > 400 {
        return Err("Too many options.".to_string());
    }
    for (k, v) in map {
        let key_ok = !k.is_empty() && k.len() <= 64 && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
        let val_ok = v.len() <= 300 && !v.chars().any(|c| c.is_control());
        if !key_ok || !val_ok || k == "version" {
            return Err(format!("Invalid option: {k}"));
        }
    }
    Ok(())
}

/// The game's data version, read from the client jar (`version.json` -> `world_version`).
pub fn world_version(client_jar: &Path) -> Option<u32> {
    let file = fs::File::open(client_jar).ok()?;
    let mut zip = zip::ZipArchive::new(file).ok()?;
    let mut entry = zip.by_name("version.json").ok()?;
    let mut text = String::new();
    entry.read_to_string(&mut text).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v["world_version"].as_u64().map(|x| x as u32)
}

/// Creates `options.txt` from the defaults, only if the instance has none yet.
pub fn seed(game_dir: &Path, client_jar: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let path = game_dir.join("options.txt");
    if map.is_empty() || path.exists() {
        return Ok(());
    }
    // Without the version line the game would run its old-format upgrade over our values.
    let Some(version) = world_version(client_jar) else {
        return Ok(());
    };
    let mut out = format!("version:{version}\n");
    for (k, v) in map {
        out.push_str(&format!("{k}:{v}\n"));
    }
    fs::create_dir_all(game_dir).map_err(es)?;
    fs::write(path, out).map_err(es)
}

/// Sets the given keys inside an existing options file, keeping every other line.
pub fn merge_into(path: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(es)?;
    let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    for (k, v) in map {
        let prefix = format!("{k}:");
        let new_line = format!("{k}:{v}");
        match lines.iter().position(|l| l.starts_with(&prefix)) {
            Some(i) => lines[i] = new_line,
            None => lines.push(new_line),
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(path, out).map_err(es)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn rejects_unsafe_options() {
        assert!(validate(&map(&[("renderDistance", "16")])).is_ok());
        assert!(validate(&map(&[("a:b", "1")])).is_err());
        assert!(validate(&map(&[("fov", "1\nversion:1")])).is_err());
        assert!(validate(&map(&[("version", "1")])).is_err());
    }

    #[test]
    fn merge_replaces_and_appends_without_touching_other_lines() {
        let path = std::env::temp_dir().join(format!("resurgence-options-{}.txt", std::process::id()));
        fs::write(&path, "version:4671\nfov:0.5\nlang:en_us\n").unwrap();
        merge_into(&path, &map(&[("fov", "1.0"), ("renderDistance", "20")])).unwrap();
        let out = fs::read_to_string(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert!(out.contains("version:4671"));
        assert!(out.contains("lang:en_us"));
        assert!(out.contains("fov:1.0"));
        assert!(!out.contains("fov:0.5"));
        assert!(out.contains("renderDistance:20"));
    }
}
