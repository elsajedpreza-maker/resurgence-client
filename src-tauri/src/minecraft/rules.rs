use super::types::Rule;

fn matches(rule: &Rule, os: &str, arch: &str) -> bool {
    if let Some(o) = &rule.os {
        if o.name.as_deref().map_or(false, |n| n != os) {
            return false;
        }
        if o.arch.as_deref().map_or(false, |a| a != arch) {
            return false;
        }
    }
    // The launcher enables no optional features (demo mode, custom resolution, quick play).
    if let Some(f) = &rule.features {
        if f.values().any(|v| *v) {
            return false;
        }
    }
    true
}

/// Mojang semantics: no rules = allowed; otherwise the last matching rule decides.
pub fn rules_allow(rules: &[Rule], os: &str, arch: &str) -> bool {
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for r in rules {
        if matches(r, os, arch) {
            allowed = r.action == "allow";
        }
    }
    allowed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minecraft::types::OsRule;

    fn rule(action: &str, os: Option<&str>) -> Rule {
        Rule {
            action: action.into(),
            os: os.map(|n| OsRule { name: Some(n.into()), arch: None }),
            features: None,
        }
    }

    #[test]
    fn empty_rules_allow() {
        assert!(rules_allow(&[], "windows", "x86_64"));
    }
    #[test]
    fn os_specific_allow() {
        let r = [rule("allow", Some("windows"))];
        assert!(rules_allow(&r, "windows", "x86_64"));
        assert!(!rules_allow(&r, "linux", "x86_64"));
    }
    #[test]
    fn disallow_overrides_when_last() {
        let r = [rule("allow", None), rule("disallow", Some("osx"))];
        assert!(rules_allow(&r, "windows", "x86_64"));
        assert!(!rules_allow(&r, "osx", "x86_64"));
    }
}
