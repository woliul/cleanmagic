use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub window_width: f32,
    pub window_height: f32,
    pub theme: Theme,
    pub auto_backup: bool,
    pub safe_mode: bool,
    pub selected_cleaners: CleanerConfig,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanerConfig {
    pub clean_temp_files: bool,
    pub clean_cache: bool,
    pub clean_registry: bool,
    pub clean_uninstall_remnants: bool,
    pub clean_browser_data: bool,
    pub clean_log_files: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            window_width: 1200.0,
            window_height: 700.0,
            theme: Theme::Dark,
            auto_backup: true,
            safe_mode: true,
            selected_cleaners: CleanerConfig::default(),
        }
    }
}

impl Default for CleanerConfig {
    fn default() -> Self {
        Self {
            clean_temp_files: true,
            clean_cache: true,
            clean_registry: true,
            clean_uninstall_remnants: true,
            clean_browser_data: false,
            clean_log_files: false,
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::get_config_path()?;
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::get_config_path()?;
        std::fs::create_dir_all(config_path.parent().unwrap())?;
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    fn get_config_path() -> anyhow::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        Ok(config_dir.join("cleanmagic").join("config.toml"))
    }
}
