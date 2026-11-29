//! Instances: separate game folders (mods, saves, options) with their own loader and settings.

use crate::instance::{self, InstanceConfig, InstanceSettings};
use crate::paths::Dirs;
use crate::settings;
use serde::Serialize;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceInfo {
    pub id: String,
    pub name: String,
    pub loader: String,
    pub custom_settings: bool,
    pub active: bool,
    pub mods: usize,
}

pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = true;
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let out: String = out.trim_matches('-').chars().take(40).collect();
    if out.is_empty() { "instance".to_string() } else { out }
}

/// Folder names are used as paths: only allow a tame alphabet.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn clean_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() || n.chars().count() > 40 || n.chars().any(|c| c.is_control()) {
        return Err("Pick a name up to 40 characters.".to_string());
    }
    Ok(n.to_string())
}

fn unique_id(dirs: &Dirs, base: &str) -> String {
    let mut id = base.to_string();
    let mut n = 2;
    while dirs.instance(&id).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

fn instance_ids(dirs: &Dirs) -> Vec<String> {
    let mut ids: Vec<String> = fs::read_dir(dirs.instances())
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| valid_id(n))
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids
}

/// The first run (or an older install) always has at least one instance.
pub fn ensure_default(dirs: &Dirs) -> Result<(), String> {
    fs::create_dir_all(dirs.instances()).map_err(es)?;
    if instance_ids(dirs).is_empty() {
        instance::save(&dirs.instance("default"), &InstanceConfig::default())?;
    }
    Ok(())
}

pub fn active_id(dirs: &Dirs) -> String {
    let wanted = settings::load(&dirs.root).active_instance.unwrap_or_else(|| "default".to_string());
    if valid_id(&wanted) && dirs.instance(&wanted).is_dir() {
        return wanted;
    }
    instance_ids(dirs).into_iter().next().unwrap_or_else(|| "default".to_string())
}

fn count_mods(dir: &Path) -> usize {
    fs::read_dir(dir.join("mods"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.ends_with(".jar") || n.ends_with(".jar.disabled")
                })
                .count()
        })
        .unwrap_or(0)
}

pub fn list(dirs: &Dirs) -> Result<Vec<InstanceInfo>, String> {
    ensure_default(dirs)?;
    let active = active_id(dirs);
    let mut out = Vec::new();
    for id in instance_ids(dirs) {
        let path = dirs.instance(&id);
        let cfg = instance::load(&path);
        out.push(InstanceInfo {
            active: id == active,
            mods: count_mods(&path),
            custom_settings: cfg.settings.is_some(),
            name: cfg.name,
            loader: cfg.loader,
            id,
        });
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

fn existing(dirs: &Dirs, id: &str) -> Result<std::path::PathBuf, String> {
    if !valid_id(id) || !dirs.instance(id).is_dir() {
        return Err("That instance no longer exists.".to_string());
    }
    Ok(dirs.instance(id))
}

/// New instances start from a copy of the default launch settings; the copy is theirs to change.
pub fn create(dirs: &Dirs, name: &str, loader: &str) -> Result<String, String> {
    let name = clean_name(name)?;
    if loader != "vanilla" && loader != "fabric" {
        return Err("That loader is not supported yet.".to_string());
    }
    ensure_default(dirs)?;
    let defaults = settings::load(&dirs.root).defaults;
    let cfg = InstanceConfig { name: name.clone(), loader: loader.to_string(), loader_version: None, settings: Some(defaults) };
    let id = unique_id(dirs, &slug(&name));
    instance::save(&dirs.instance(&id), &cfg)?;
    Ok(id)
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(es)?;
    for e in fs::read_dir(src).map_err(es)? {
        let e = e.map_err(es)?;
        let from = e.path();
        let to = dst.join(e.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(es)?;
        }
    }
    Ok(())
}

pub fn duplicate(dirs: &Dirs, id: &str) -> Result<String, String> {
    let src = existing(dirs, id)?;
    let mut cfg = instance::load(&src);
    let name: String = format!("{} (copy)", cfg.name).chars().take(40).collect();
    let new_id = unique_id(dirs, &slug(&name));
    let dst = dirs.instance(&new_id);
    copy_dir(&src, &dst)?;
    cfg.name = name;
    instance::save(&dst, &cfg)?;
    Ok(new_id)
}

pub fn rename(dirs: &Dirs, id: &str, name: &str) -> Result<(), String> {
    let dir = existing(dirs, id)?;
    let mut cfg = instance::load(&dir);
    cfg.name = clean_name(name)?;
    instance::save(&dir, &cfg)
}

pub fn set_active(dirs: &Dirs, id: &str) -> Result<(), String> {
    existing(dirs, id)?;
    let mut s = settings::load(&dirs.root);
    s.active_instance = Some(id.to_string());
    settings::save(&dirs.root, &s)
}

pub fn delete(dirs: &Dirs, id: &str) -> Result<(), String> {
    let dir = existing(dirs, id)?;
    let ids = instance_ids(dirs);
    if ids.len() <= 1 {
        return Err("You need at least one instance.".to_string());
    }
    let was_active = active_id(dirs) == id;
    fs::remove_dir_all(&dir).map_err(es)?;
    if was_active {
        if let Some(next) = ids.into_iter().find(|i| i != id) {
            set_active(dirs, &next)?;
        }
    }
    Ok(())
}

pub fn get_config(dirs: &Dirs, id: &str) -> Result<InstanceConfig, String> {
    Ok(instance::load(&existing(dirs, id)?))
}

pub fn set_loader(dirs: &Dirs, id: &str, loader: &str) -> Result<(), String> {
    if loader != "vanilla" && loader != "fabric" {
        return Err("That loader is not supported yet.".to_string());
    }
    let dir = existing(dirs, id)?;
    let mut cfg = instance::load(&dir);
    cfg.loader = loader.to_string();
    cfg.loader_version = None;
    instance::save(&dir, &cfg)
}

/// `None` makes the instance follow the launcher's defaults again.
pub fn set_settings(dirs: &Dirs, id: &str, values: Option<InstanceSettings>) -> Result<(), String> {
    let dir = existing(dirs, id)?;
    let clean = match values {
        Some(s) => {
            let s = s.sanitized()?;
            if !s.java_path.is_empty() {
                crate::java::check_java(&s.java_path, crate::target::JAVA_MAJOR as u32)?;
            }
            Some(s)
        }
        None => None,
    };
    let mut cfg = instance::load(&dir);
    cfg.settings = clean;
    instance::save(&dir, &cfg)
}

// ---- export / import (a zip of the instance folder) -----------------------------------

fn add_dir(
    zip: &mut zip::ZipWriter<fs::File>,
    root: &Path,
    dir: &Path,
    opts: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    for e in fs::read_dir(dir).map_err(es)? {
        let path = e.map_err(es)?.path();
        let rel = path.strip_prefix(root).map_err(es)?.to_string_lossy().replace('\\', "/");
        if path.is_dir() {
            if rel == "logs" || rel == "crash-reports" {
                continue;
            }
            add_dir(zip, root, &path, opts)?;
        } else {
            zip.start_file(rel, opts).map_err(es)?;
            zip.write_all(&fs::read(&path).map_err(es)?).map_err(es)?;
        }
    }
    Ok(())
}

/// Saves `<id>.resurgence.zip` to the Desktop and returns its path.
pub fn export(dirs: &Dirs, id: &str) -> Result<String, String> {
    let src = existing(dirs, id)?;
    let out_dir = dirs::desktop_dir()
        .or_else(dirs::home_dir)
        .ok_or("No folder to save the export to.")?;
    let mut out = out_dir.join(format!("{id}.resurgence.zip"));
    let mut n = 2;
    while out.exists() {
        out = out_dir.join(format!("{id}-{n}.resurgence.zip"));
        n += 1;
    }
    let mut zip = zip::ZipWriter::new(fs::File::create(&out).map_err(es)?);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    add_dir(&mut zip, &src, &src, opts)?;
    zip.finish().map_err(es)?;
    Ok(out.to_string_lossy().into_owned())
}

fn extract_all(zip: &mut zip::ZipArchive<fs::File>, dir: &Path) -> Result<(), String> {
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(es)?;
        // enclosed_name rejects paths that try to escape the folder ("../x", absolute paths).
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let target = dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(es)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(es)?;
            }
            let mut out = fs::File::create(&target).map_err(es)?;
            std::io::copy(&mut entry, &mut out).map_err(es)?;
        }
    }
    Ok(())
}

pub fn import(dirs: &Dirs, path: &Path) -> Result<String, String> {
    let is_zip = path.extension().map_or(false, |e| e.to_string_lossy().to_lowercase() == "zip");
    if !is_zip {
        return Err("Choose a .zip exported from Resurgence.".to_string());
    }
    let mut zip = zip::ZipArchive::new(fs::File::open(path).map_err(es)?).map_err(es)?;
    if zip.len() > 100_000 {
        return Err("That archive is too large.".to_string());
    }
    let text = {
        let mut f = zip
            .by_name("instance.json")
            .map_err(|_| "That zip is not a Resurgence instance export.".to_string())?;
        let mut s = String::new();
        f.read_to_string(&mut s).map_err(es)?;
        s
    };
    let mut cfg: InstanceConfig = serde_json::from_str(&text).map_err(es)?;
    if cfg.loader != "vanilla" && cfg.loader != "fabric" {
        cfg.loader = "vanilla".to_string();
    }
    // A downloaded pack must not choose which program the launcher runs.
    if let Some(s) = cfg.settings.as_mut() {
        s.java_path.clear();
    }
    cfg.name = clean_name(&cfg.name).unwrap_or_else(|_| "Imported".to_string());
    ensure_default(dirs)?;
    let id = unique_id(dirs, &slug(&cfg.name));
    let dir = dirs.instance(&id);
    fs::create_dir_all(&dir).map_err(es)?;
    if let Err(e) = extract_all(&mut zip, &dir) {
        let _ = fs::remove_dir_all(&dir);
        return Err(e);
    }
    instance::save(&dir, &cfg)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_safe_folder_names() {
        assert_eq!(slug("My Cool Pack!"), "my-cool-pack");
        assert_eq!(slug("  ../etc  "), "etc");
        assert_eq!(slug("???"), "instance");
        assert!(valid_id(&slug("Hello World")));
    }

    #[test]
    fn rejects_bad_ids() {
        assert!(valid_id("default"));
        assert!(!valid_id("../x"));
        assert!(!valid_id("a/b"));
        assert!(!valid_id(""));
    }
}
