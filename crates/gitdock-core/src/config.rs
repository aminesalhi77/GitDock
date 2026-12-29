use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::{config_path, gitdock_config_dir};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub scan_roots: Vec<PathBuf>,
    #[serde(default)]
    pub include_unknown_executables: bool,
    #[serde(default)]
    pub github_metadata: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default)]
    pub watch: bool,
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default)]
    pub download_dir: Option<PathBuf>,
    /// Optional GitHub token for Discover. Stored in config.json only; never logged.
    #[serde(default)]
    pub github_token: String,
}

fn default_theme() -> String {
    "system".into()
}

fn default_accent() -> String {
    "terracotta".into()
}

pub const ACCENT_PRESETS: &[&str] = &[
    "terracotta",
    "ocean",
    "forest",
    "amber",
    "violet",
    "slate",
    "system",
];

pub fn normalize_accent(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase();
    if ACCENT_PRESETS.contains(&s.as_str()) {
        s
    } else {
        "terracotta".into()
    }
}

fn default_bind() -> String {
    "127.0.0.1:4781".into()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scan_roots: Vec::new(),
            include_unknown_executables: false,
            github_metadata: false,
            theme: default_theme(),
            accent: default_accent(),
            watch: false,
            bind: default_bind(),
            download_dir: None,
            github_token: String::new(),
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let path = config_path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)?;
        let cfg: Self = serde_json::from_str(&text)?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let dir = gitdock_config_dir();
        fs::create_dir_all(&dir)?;
        let path = config_path();
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, data)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn scan_roots_or_default(&self) -> Vec<PathBuf> {
        if self.scan_roots.is_empty() {
            crate::paths::default_scan_roots()
        } else {
            self.scan_roots.clone()
        }
    }

    pub fn download_dir_or_default(&self) -> PathBuf {
        self.download_dir
            .clone()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(crate::paths::default_download_dir)
    }

    pub fn accent_or_default(&self) -> String {
        normalize_accent(&self.accent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_persists_round_trip() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.accent, "terracotta");
        cfg.accent = normalize_accent("Violet");
        let json = serde_json::to_string(&cfg).unwrap();
        let back: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.accent, "violet");
        assert_eq!(normalize_accent("nope"), "terracotta");
        assert_eq!(normalize_accent("system"), "system");
        assert!(json.contains("\"accent\":\"violet\""));
    }
}
