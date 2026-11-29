//! The single place that pins what this launcher targets.

pub const MINECRAFT_VERSION: &str = "1.21.11";
/// Java major version required by the target Minecraft version.
pub const JAVA_MAJOR: u8 = 21;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_1_21_11_on_java_21() {
        assert_eq!(MINECRAFT_VERSION, "1.21.11");
        assert_eq!(JAVA_MAJOR, 21);
    }
}
