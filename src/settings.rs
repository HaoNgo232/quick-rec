use anyhow::{Context, Result};
use global_hotkey::hotkey::HotKey;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
pub const DEFAULT_REGION_HOTKEY: &str = "Win+Shift+R";
#[cfg(not(target_os = "windows"))]
pub const DEFAULT_REGION_HOTKEY: &str = "Super+Shift+R";
#[cfg(target_os = "windows")]
pub const DEFAULT_FULLSCREEN_HOTKEY: &str = "Win+Shift+F";
#[cfg(not(target_os = "windows"))]
pub const DEFAULT_FULLSCREEN_HOTKEY: &str = "Super+Shift+F";
pub const FALLBACK_REGION_HOTKEY: &str = "Ctrl+Shift+R";
pub const FALLBACK_FULLSCREEN_HOTKEY: &str = "Ctrl+Shift+F";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub region_hotkey: String,
    pub fullscreen_hotkey: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            region_hotkey: DEFAULT_REGION_HOTKEY.to_string(),
            fullscreen_hotkey: DEFAULT_FULLSCREEN_HOTKEY.to_string(),
        }
    }
}

impl Settings {
    /// Returns the default configuration file path: `dirs::config_dir()/quick-rec/settings.json`.
    pub fn default_path() -> PathBuf {
        let base = dirs::config_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("quick-rec").join("settings.json")
    }

    /// Loads settings from the default configuration path, falling back to defaults if missing.
    pub fn load() -> Result<Self> {
        Self::load_from(&Self::default_path())
    }

    /// Loads settings from a specific path, returning defaults if the file does not exist.
    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read settings from {:?}", path))?;
        let settings: Self = serde_json::from_str(&raw)
            .with_context(|| format!("Failed to parse settings JSON at {:?}", path))?;
        Ok(settings)
    }

    /// Persists settings to the default configuration path.
    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::default_path())
    }

    /// Persists settings to a specific path, creating parent directories if needed.
    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create settings directory {:?}", parent))?;
        }
        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize settings")?;
        std::fs::write(path, json)
            .with_context(|| format!("Failed to write settings to {:?}", path))?;
        Ok(())
    }

    /// Resets hotkey bindings to platform defaults.
    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }
}

/// Normalizes user-friendly hotkey strings (e.g. `Win+Shift+R`) to `global-hotkey` syntax (`Super+Shift+R`).
pub fn normalize_hotkey_str(input: &str) -> String {
    input
        .split('+')
        .map(|part| {
            let trimmed = part.trim();
            if trimmed.eq_ignore_ascii_case("win") || trimmed.eq_ignore_ascii_case("meta") {
                "Super"
            } else if trimmed.eq_ignore_ascii_case("ctrl")
                || trimmed.eq_ignore_ascii_case("control")
            {
                "Control"
            } else {
                trimmed
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Formats an internal Hotkey Binding string for display, using Windows-native
/// modifier names (`Win`/`Ctrl`) on Windows and Linux-native names
/// (`Super`/`Ctrl`) elsewhere. Parsing stays backward compatible via
/// [`normalize_hotkey_str`]: saved `Super+Shift+...` and `Win+Shift+...`
/// configurations both keep working on every platform.
pub fn format_hotkey_display(input: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        format_hotkey_display_windows(input)
    }
    #[cfg(not(target_os = "windows"))]
    {
        format_hotkey_display_unix(input)
    }
}

pub fn format_hotkey_display_windows(input: &str) -> String {
    input
        .split('+')
        .map(|part| {
            let trimmed = part.trim();
            if trimmed.eq_ignore_ascii_case("super")
                || trimmed.eq_ignore_ascii_case("meta")
                || trimmed.eq_ignore_ascii_case("win")
            {
                "Win"
            } else if trimmed.eq_ignore_ascii_case("control")
                || trimmed.eq_ignore_ascii_case("ctrl")
            {
                "Ctrl"
            } else {
                trimmed
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub fn format_hotkey_display_unix(input: &str) -> String {
    input
        .split('+')
        .map(|part| {
            let trimmed = part.trim();
            if trimmed.eq_ignore_ascii_case("win")
                || trimmed.eq_ignore_ascii_case("meta")
                || trimmed.eq_ignore_ascii_case("super")
            {
                "Super"
            } else if trimmed.eq_ignore_ascii_case("control")
                || trimmed.eq_ignore_ascii_case("ctrl")
            {
                "Ctrl"
            } else {
                trimmed
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Parses a hotkey string into a `global_hotkey::hotkey::HotKey`.
pub fn parse_hotkey(input: &str) -> Result<HotKey> {
    let normalized = normalize_hotkey_str(input);
    normalized
        .parse::<HotKey>()
        .map_err(|e| anyhow::anyhow!("Invalid hotkey '{}': {:?}", input, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_settings_defaults_and_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("quick-rec").join("settings.json");

        // Missing file yields defaults
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded.region_hotkey, DEFAULT_REGION_HOTKEY);
        assert_eq!(loaded.fullscreen_hotkey, DEFAULT_FULLSCREEN_HOTKEY);

        // Save custom settings and reload
        let custom = Settings {
            region_hotkey: FALLBACK_REGION_HOTKEY.to_string(),
            fullscreen_hotkey: FALLBACK_FULLSCREEN_HOTKEY.to_string(),
        };
        custom.save_to(&path).unwrap();
        assert!(path.exists());

        let reloaded = Settings::load_from(&path).unwrap();
        assert_eq!(reloaded, custom);
    }

    #[test]
    fn test_hotkey_normalization_and_parsing() {
        assert_eq!(normalize_hotkey_str("Win+Shift+R"), "Super+Shift+R");
        assert_eq!(normalize_hotkey_str("Ctrl+Shift+F"), "Control+Shift+F");
        assert!(parse_hotkey("Super+Shift+R").is_ok());
        assert!(parse_hotkey("Win+Shift+F").is_ok());
        assert!(parse_hotkey("Ctrl+Shift+R").is_ok());
        assert!(parse_hotkey("Ctrl+Shift+F").is_ok());
    }

    #[test]
    fn test_hotkey_full_word_control_normalizes_case_insensitively() {
        // Bare "CONTROL"/"Control" normalize to canonical "Control" but still
        // parse (backward compat with existing saved configs).
        assert_eq!(normalize_hotkey_str("CONTROL+Shift+R"), "Control+Shift+R");
        assert_eq!(normalize_hotkey_str("Control+Shift+R"), "Control+Shift+R");
        assert!(parse_hotkey("CONTROL+Shift+R").is_ok());
    }

    #[test]
    fn test_hotkey_display_formatting_windows_vs_unix() {
        // Windows-native labels: `Win`/`Ctrl` regardless of saved spelling.
        assert_eq!(
            format_hotkey_display_windows("Super+Shift+R"),
            "Win+Shift+R"
        );
        assert_eq!(format_hotkey_display_windows("Win+Shift+F"), "Win+Shift+F");
        assert_eq!(
            format_hotkey_display_windows("Control+Shift+R"),
            "Ctrl+Shift+R"
        );
        // Unix labels keep `Super`/`Ctrl` terminology.
        assert_eq!(
            format_hotkey_display_unix("Win+Shift+R"),
            "Super+Shift+R"
        );
        assert_eq!(
            format_hotkey_display_unix("Super+Shift+F"),
            "Super+Shift+F"
        );
        assert_eq!(
            format_hotkey_display_unix("Control+Shift+F"),
            "Ctrl+Shift+F"
        );
        // Backward-compatible parse: both spellings register on every platform.
        assert!(parse_hotkey("Super+Shift+R").is_ok());
        assert!(parse_hotkey("Win+Shift+R").is_ok());
        // Display formatter tracks the platform defaults.
        assert_eq!(format_hotkey_display(DEFAULT_REGION_HOTKEY), DEFAULT_REGION_HOTKEY);
        assert_eq!(
            format_hotkey_display(DEFAULT_FULLSCREEN_HOTKEY),
            DEFAULT_FULLSCREEN_HOTKEY
        );
    }
}
