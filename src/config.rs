use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub hotkey: u32,
    pub hold: bool,
    pub walk: bool,
    pub anywhere: bool,
    pub jason_only: bool,
    pub reactions: bool,
    pub wanted: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: b'N' as u32,
            hold: false,
            walk: true,
            anywhere: false,
            jason_only: true,
            reactions: true,
            wanted: true,
        }
    }
}

pub fn load(path: &Path) -> Result<Config, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let config: Config =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if !(1..=254).contains(&config.hotkey) {
        return Err(format!("{}: hotkey must be in 1..=254", path.display()));
    }
    Ok(config)
}

pub fn save(path: &Path, config: &Config) -> Result<(), String> {
    let data = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    let temp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&temp, data).map_err(|e| format!("{}: {e}", temp.display()))?;
    std::fs::rename(&temp, path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_roundtrip_and_validation() {
        let path =
            std::env::temp_dir().join(format!("vipiss-config-test-{}.json", std::process::id()));
        let original = Config {
            hotkey: 123,
            hold: true,
            reactions: false,
            ..Config::default()
        };
        save(&path, &original).unwrap();
        assert_eq!(load(&path).unwrap(), original);
        std::fs::write(&path, r#"{"hotkey":255}"#).unwrap();
        assert!(load(&path).is_err());
        std::fs::write(&path, r#"{"hold":"yes"}"#).unwrap();
        assert!(load(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ignores_old_config_when_new_config_is_missing() {
        let dir =
            std::env::temp_dir().join(format!("vipiss-config-dir-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("VIPiss.json");
        let legacy = dir.join("JasonPiss.json");
        std::fs::write(&legacy, "invalid").unwrap();
        assert_eq!(load(&path).unwrap(), Config::default());
        assert!(!path.exists());
        std::fs::remove_file(legacy).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
