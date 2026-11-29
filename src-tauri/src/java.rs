use std::process::Command;

#[cfg(windows)]
pub fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
}
#[cfg(not(windows))]
pub fn hide_console(_cmd: &mut Command) {}

/// Reads the major version out of `java -version` output ("21.0.1" -> 21, "1.8.0_292" -> 8).
pub fn parse_major(output: &str) -> Option<u32> {
    let start = output.find('"')?;
    let rest = &output[start + 1..];
    let end = rest.find('"')?;
    let mut parts = rest[..end].split(|c| c == '.' || c == '_' || c == '-' || c == '+');
    let first: u32 = parts.next()?.parse().ok()?;
    if first == 1 {
        parts.next()?.parse().ok()
    } else {
        Some(first)
    }
}

fn major_of(java: &str) -> Option<u32> {
    let mut cmd = Command::new(java);
    cmd.arg("-version");
    hide_console(&mut cmd);
    let out = cmd.output().ok()?;
    parse_major(&String::from_utf8_lossy(&out.stderr))
}

/// Finds a Java of at least `min` major version: JAVA_HOME first, then PATH.
pub fn find_java(min: u32) -> Result<String, String> {
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    let mut candidates: Vec<String> = Vec::new();
    if let Ok(home) = std::env::var("JAVA_HOME") {
        candidates.push(std::path::Path::new(&home).join("bin").join(exe).to_string_lossy().into_owned());
    }
    candidates.push("java".to_string());
    for c in candidates {
        if major_of(&c).map_or(false, |m| m >= min) {
            return Ok(c);
        }
    }
    Err(format!("Java {min} or newer was not found. Install Java {min} and try again."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_java_versions() {
        assert_eq!(parse_major("java version \"21.0.12.1\" 2026-08-18 LTS"), Some(21));
        assert_eq!(parse_major("openjdk version \"17.0.9\" 2023-10-17"), Some(17));
        assert_eq!(parse_major("java version \"1.8.0_292\""), Some(8));
        assert_eq!(parse_major("nothing here"), None);
    }
}

/// Checks a user-chosen Java executable.
pub fn check_java(path: &str, min: u32) -> Result<(), String> {
    if !std::path::Path::new(path).is_absolute() {
        return Err("Use the full path to java.exe (for example C:\\Program Files\\Java\\jdk-21\\bin\\java.exe).".to_string());
    }
    match major_of(path) {
        Some(m) if m >= min => Ok(()),
        Some(m) => Err(format!("That Java is version {m}, but Java {min} or newer is needed.")),
        None => Err("That file could not be run as Java.".to_string()),
    }
}

/// The Java the launcher would use automatically.
pub fn detect(min: u32) -> Option<(String, u32)> {
    let path = find_java(min).ok()?;
    let major = major_of(&path)?;
    Some((path, major))
}
