use crate::types::Config;
use std::path::PathBuf;

pub fn load_config(config_path: &PathBuf) -> Config {
    let Ok(content) = std::fs::read_to_string(config_path) else {
        return Config::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save_config(config: &Config, config_path: &PathBuf) -> Result<(), String> {
    if let Some(parent) = config_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(config_path, json).map_err(|e| e.to_string())
}

pub fn resolve_claude_dir(config: &Config) -> PathBuf {
    if let Some(custom) = &config.claude_dir {
        return PathBuf::from(custom);
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("/"))
        .join(".claude")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_load_roundtrip() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("config.json");
        let mut config = Config::default();
        config.project_budgets.insert("voice-assistant".to_string(), 10.0);
        config.project_name_overrides.insert(
            "-home-steven-projects-voice-assistant".to_string(),
            "ESP32 Assistant".to_string(),
        );
        save_config(&config, &path).unwrap();
        let loaded = load_config(&path);
        assert_eq!(loaded.project_budgets.get("voice-assistant"), Some(&10.0));
        assert_eq!(
            loaded.project_name_overrides.get("-home-steven-projects-voice-assistant"),
            Some(&"ESP32 Assistant".to_string())
        );
    }

    #[test]
    fn test_load_returns_default_when_file_missing() {
        let path = PathBuf::from("/nonexistent/path/config.json");
        let config = load_config(&path);
        assert!(config.project_budgets.is_empty());
    }

    #[test]
    fn test_resolve_claude_dir_default() {
        let config = Config::default();
        let dir = resolve_claude_dir(&config);
        assert!(dir.to_str().unwrap().ends_with(".claude"));
    }

    #[test]
    fn test_resolve_claude_dir_custom() {
        let mut config = Config::default();
        config.claude_dir = Some("/custom/path/.claude".to_string());
        let dir = resolve_claude_dir(&config);
        assert_eq!(dir, PathBuf::from("/custom/path/.claude"));
    }
}
