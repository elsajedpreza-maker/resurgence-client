use super::{rules::rules_allow, types::*};
use std::collections::HashMap;

pub fn substitute(s: &str, vars: &HashMap<String, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("${{{k}}}"), v);
    }
    out
}

fn expand(args: &[Arg], vars: &HashMap<String, String>, os: &str, arch: &str) -> Vec<String> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Arg::Plain(s) => out.push(substitute(s, vars)),
            Arg::Conditional { rules, value } => {
                if rules_allow(rules, os, arch) {
                    match value {
                        OneOrMany::One(s) => out.push(substitute(s, vars)),
                        OneOrMany::Many(v) => out.extend(v.iter().map(|s| substitute(s, vars))),
                    }
                }
            }
        }
    }
    out
}

/// Full argument list for `java`: memory, JVM args, main class, game args.
pub fn build_command_args(
    meta: &VersionMeta,
    vars: &HashMap<String, String>,
    os: &str,
    arch: &str,
    ram_mb: u32,
    extra_jvm: &[String],
    extra_game: &[String],
) -> Vec<String> {
    let mut v = vec![format!("-Xmx{ram_mb}M")];
    v.extend(expand(&meta.arguments.jvm, vars, os, arch));
    v.extend(extra_jvm.iter().cloned());
    v.push(meta.main_class.clone());
    v.extend(expand(&meta.arguments.game, vars, os, arch));
    v.extend(extra_game.iter().cloned());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta() -> VersionMeta {
        serde_json::from_str(
            r#"{
              "id":"t","mainClass":"net.minecraft.client.main.Main","type":"release",
              "assetIndex":{"id":"1","url":"u","sha1":"s"},
              "downloads":{"client":{"url":"u","sha1":"s"}},
              "libraries":[],
              "arguments":{
                "game":["--username","${auth_player_name}",
                  {"rules":[{"action":"allow","features":{"is_demo_user":true}}],"value":"--demo"}],
                "jvm":[{"rules":[{"action":"allow","os":{"name":"windows"}}],"value":["-XX:WinOnly"]},
                  "-cp","${classpath}"]
              }
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn builds_expected_command() {
        let vars: HashMap<String, String> = [
            ("auth_player_name".to_string(), "Steve".to_string()),
            ("classpath".to_string(), "a.jar".to_string()),
        ]
        .into_iter()
        .collect();
        let win = build_command_args(&meta(), &vars, "windows", "x86_64", 2048, &[], &[]);
        assert_eq!(win[0], "-Xmx2048M");
        assert!(win.contains(&"-XX:WinOnly".to_string()));
        assert!(!win.contains(&"--demo".to_string()));
        let main = win.iter().position(|a| a == "net.minecraft.client.main.Main").unwrap();
        let user = win.iter().position(|a| a == "--username").unwrap();
        assert!(main < user);
        assert_eq!(win[user + 1], "Steve");

        let linux = build_command_args(&meta(), &vars, "linux", "x86_64", 2048, &[], &[]);
        assert!(!linux.contains(&"-XX:WinOnly".to_string()));
    }
}
