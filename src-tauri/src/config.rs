use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::sports::Sport;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlassThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: GlassThemeMode,
    pub glass_opacity: f32,
    pub glass_blur: u32,
    pub hover_to_expand: bool,
    pub refresh_interval_secs: u64,
    pub auto_cycle_secs: u64,
    pub enabled_sports: Vec<Sport>,
    pub enabled_leagues: Vec<String>,
    pub favorite_leagues: Vec<String>,
    pub hidden_favorite_leagues: Vec<String>,
    pub favorite_entities: Vec<String>,
    pub hidden_favorite_entities: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: GlassThemeMode::Dark,
            glass_opacity: 0.68,
            glass_blur: 28,
            hover_to_expand: true,
            refresh_interval_secs: 25,
            auto_cycle_secs: 12,
            enabled_sports: Sport::ALL.to_vec(),
            enabled_leagues: vec![
                "tur.1".to_string(),
                "uefa.champions".to_string(),
                "eng.1".to_string(),
                "esp.1".to_string(),
                "ger.1".to_string(),
                "ita.1".to_string(),
                "nba".to_string(),
                "euroleague".to_string(),
                "f1".to_string(),
                "atp".to_string(),
                "wta".to_string(),
            ],
            favorite_leagues: vec![
                "tur.1".to_string(),
                "uefa.champions".to_string(),
                "eng.1".to_string(),
                "nba".to_string(),
                "f1".to_string(),
                "atp".to_string(),
            ],
            hidden_favorite_leagues: Vec::new(),
            favorite_entities: vec![
                "GS".to_string(),
                "RMA".to_string(),
                "LAL".to_string(),
                "VER".to_string(),
                "ALC".to_string(),
            ],
            hidden_favorite_entities: Vec::new(),
        }
    }
}

impl AppConfig {
    /// Stored inside the OS AppData / Application Support directory:
    /// - Windows: %APPDATA%\berksemerci\notch-score\config\config.json
    /// - macOS:   ~/Library/Application Support/com.berksemerci.notch-score/config.json
    fn config_path() -> Option<PathBuf> {
        let dirs = ProjectDirs::from("com", "berksemerci", "notch-score")?;
        Some(dirs.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
