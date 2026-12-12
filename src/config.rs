use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::platform::default_top_margin;
use crate::sports::{DataSourceMode, Sport};
use crate::ui::theme::GlassThemeMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub theme: GlassThemeMode,
    pub glass_opacity: f32,
    pub hover_to_expand: bool,
    pub top_margin_px: f32,
    pub refresh_interval_secs: u64,
    pub auto_cycle_secs: u64,
    pub data_mode: DataSourceMode,
    pub enabled_sports: Vec<Sport>,
    pub favorites: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: GlassThemeMode::Dark,
            glass_opacity: 0.80,
            hover_to_expand: true,
            top_margin_px: default_top_margin(),
            refresh_interval_secs: 25,
            auto_cycle_secs: 12,
            data_mode: DataSourceMode::LiveApi,
            enabled_sports: Sport::ALL.to_vec(),
            favorites: Vec::new(),
        }
    }
}

impl AppConfig {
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
