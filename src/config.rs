//! Everything the user can configure, and saving/loading it as JSON.
//!
//! File location (from eframe):
//! * Windows: `%APPDATA%\Syncro Engine\data\config.json`
//! * Linux:   `~/.local/share/syncroengine/config.json`
//! * macOS:   `~/Library/Application Support/Syncro-Engine/config.json`

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::esp::EspSettings;
use crate::freecam::FreeCamSettings;
use crate::home::Section;

pub const APP_ID: &str = "Syncro Engine";

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub esp: EspSettings,
    pub freecam: FreeCamSettings,

    /// Save automatically shortly after any change.
    pub auto_save: bool,
    /// Interface zoom, 1.0 = 100%.
    pub ui_scale: f32,
    /// Open on the page you were last on.
    pub remember_section: bool,
    pub last_section: Section,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            esp: EspSettings::default(),
            freecam: FreeCamSettings::default(),
            auto_save: true,
            ui_scale: 1.0,
            remember_section: true,
            last_section: Section::default(),
        }
    }
}

impl Config {
    pub fn path() -> Option<PathBuf> {
        eframe::storage_dir(APP_ID).map(|dir| dir.join("config.json"))
    }

    /// Load from disk. A missing file gives defaults silently;
    /// an unreadable one gives defaults plus an error message.
    pub fn load() -> (Self, Option<String>) {
        let Some(path) = Self::path() else {
            return (Self::default(), None);
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(e) => return (Self::default(), Some(format!("Couldn't read config: {e}"))),
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(mut cfg) => {
                cfg.esp.restore_labels();
                cfg.ui_scale = cfg.ui_scale.clamp(0.5, 2.0);
                (cfg, None)
            }
            Err(e) => (
                Self::default(),
                Some(format!("Config file was invalid, using defaults ({e})")),
            ),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Write `json` (from [`Config::to_json`]) to the config file.
    pub fn write(json: &str) -> Result<(), String> {
        let path = Self::path().ok_or("No config folder on this system")?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Write to a temp file first so a crash mid-write can't corrupt the config.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }
}

/// Open the folder containing the config file in the system file manager.
pub fn open_config_folder() {
    let Some(dir) = Config::path().and_then(|p| p.parent().map(PathBuf::from)) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let cmd = "xdg-open";
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_values_and_labels() {
        let mut cfg = Config::default();
        cfg.esp.players[1].enabled = true;
        cfg.esp.car_tiers[2].cars[0].color = eframe::egui::Color32::from_rgb(1, 2, 3);
        cfg.freecam.speed = 42.0;
        cfg.freecam.toggle_key = eframe::egui::Key::F9;
        cfg.last_section = Section::FreeCam;

        let json = cfg.to_json();
        let mut back: Config = serde_json::from_str(&json).unwrap();
        back.esp.restore_labels();

        assert_eq!(back.to_json(), json);
        assert_eq!(back.esp.players[1].label, "Robbers");
        assert_eq!(back.esp.car_tiers[3].name, "Exotic");
        assert_eq!(back.esp.car_tiers[2].cars[0].label, "Royal J");
    }

    #[test]
    fn renamed_option_gets_new_defaults() {
        let mut cfg = Config::default();
        cfg.esp.loot[2].enabled = true;
        cfg.esp.loot[3].enabled = true;
        // Pretend the saved file was written when loot[2] was called "Rare" and blue.
        let json = cfg
            .to_json()
            .replacen("\"label\": \"Epic\"", "\"label\": \"Rare\"", 1);
        let mut back: Config = serde_json::from_str(&json).unwrap();
        back.esp.restore_labels();

        let d = EspSettings::default();
        assert_eq!(back.esp.loot[2].label, "Epic");
        assert_eq!(back.esp.loot[2].color, d.loot[2].color);
        assert!(!back.esp.loot[2].enabled); // reset
        assert!(back.esp.loot[3].enabled); // untouched
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let back: Config = serde_json::from_str(r#"{"auto_save": false}"#).unwrap();
        assert!(!back.auto_save);
        assert_eq!(back.freecam.speed, FreeCamSettings::default().speed);
    }
}
