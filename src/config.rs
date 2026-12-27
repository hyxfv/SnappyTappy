use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SocdMode {
    #[default]
    LastInput,
    Neutral,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum KeyLayout {
    #[default]
    Wasd,
    ArrowKeys,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub mode: SocdMode,
    #[serde(default)]
    pub layout: KeyLayout,
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            mode: SocdMode::LastInput,
            layout: KeyLayout::Wasd,
        }
    }
}

impl AppConfig {
    pub fn is_portable_mode() -> bool {
        if cfg!(feature = "portable") {
            return true;
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| {
                p.parent()
                    .map(|d| d.join("portable.flag").exists() || d.join("config.toml").exists())
            })
            .unwrap_or(false)
    }

    pub fn config_path() -> Result<PathBuf> {
        if Self::is_portable_mode() {
            return Ok(std::env::current_exe()?
                .parent()
                .context("executable has no parent directory")?
                .join("config.toml"));
        }
        let dirs = ProjectDirs::from("io", "SnappyTappy", "SnappyTappy")
            .context("failed to resolve config directory")?;
        Ok(dirs.config_dir().join("config.toml"))
    }

    pub fn load_or_create() -> Result<Self> {
        let path = Self::config_path()?;
        if !path.exists() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let cfg = Self::default();
            cfg.save()?;
            return Ok(cfg);
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}
