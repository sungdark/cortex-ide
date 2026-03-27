use directories::ProjectDirs;
use std::fs;
use std::io;
use std::path::PathBuf;

use super::Settings;

/// Get the platform-specific config directory for Cortex
pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("com", "CortexFoundation", "Cortex")
        .map(|proj| proj.config_dir().to_path_buf())
}

/// Get the settings file path
pub fn settings_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

/// Load settings from disk, return default if file doesn't exist
pub fn load_settings() -> Settings {
    settings_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Save settings to disk
pub fn save_settings(settings: &Settings) -> io::Result<()> {
    let path = settings_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Config directory not found"))?;

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(settings)?;
    fs::write(&path, json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip() {
        let settings = Settings {
            ai_banner_dismissed: true,
        };

        // We need to test the logic, but since settings_path() uses system dirs,
        // we just verify the serialization works
        let json = serde_json::to_string_pretty(&settings).expect("Failed to serialize");
        assert!(json.contains("ai_banner_dismissed"));
        assert!(json.contains("true"));

        let loaded: Settings = serde_json::from_str(&json).expect("Failed to deserialize");
        assert_eq!(loaded.ai_banner_dismissed, true);
    }

    #[test]
    fn default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.ai_banner_dismissed, false);
    }
}
