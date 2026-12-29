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
    #[serde(default)]
    pub watch: bool,
    #[serde(default = "default_bind")]
    pub bind: String,
}

fn default_theme() -> String {
    "system".into()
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
            watch: false,
            bind: default_bind(),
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
}
