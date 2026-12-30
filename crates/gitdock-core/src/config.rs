use std::fmt;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::{config_path, gitdock_config_dir};

#[derive(Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub scan_roots: Vec<PathBuf>,
    #[serde(default)]
    pub include_unknown_executables: bool,
    #[serde(default)]
    pub github_metadata: bool,
    /// When true (default), scan and All list GitHub-provenance tools only.
    #[serde(default = "default_true")]
    pub github_only: bool,
    /// Index git checkouts whose origin is not github.com.
    #[serde(default)]
    pub include_other_git: bool,
    /// Index AppImages, .desktop entries, and .app bundles without GitHub metadata.
    #[serde(default)]
    pub include_local_apps: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    /// Geometry skin: paper (default), forge, garden, night.
    #[serde(default = "default_skin")]
    pub skin: String,
    #[serde(default)]
    pub watch: bool,
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default)]
    pub download_dir: Option<PathBuf>,
    /// Optional GitHub token for Discover. Stored in config.json only; never logged.
    #[serde(default)]
    pub github_token: String,
    /// Skip the startup animation. Off by default: it plays on every launch.
    #[serde(default)]
    pub skip_intro: bool,
}

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "system".into()
}

fn default_accent() -> String {
    "terracotta".into()
}

fn default_skin() -> String {
    "paper".into()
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

pub const SKIN_PRESETS: &[&str] = &["paper", "forge", "garden", "night"];

pub fn normalize_skin(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase();
    if SKIN_PRESETS.contains(&s.as_str()) {
        s
    } else {
        "paper".into()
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
            github_only: true,
            include_other_git: false,
            include_local_apps: false,
            theme: default_theme(),
            accent: default_accent(),
            skin: default_skin(),
            watch: false,
            bind: default_bind(),
            download_dir: None,
            github_token: String::new(),
            skip_intro: false,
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

    /// Backup/export JSON without `github_token` or any auth secret.
    pub fn export_public(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap_or_else(|_| serde_json::json!({}));
        if let Some(obj) = v.as_object_mut() {
            obj.remove("github_token");
            obj.insert(
                "github_token_set".into(),
                serde_json::Value::Bool(!self.github_token.is_empty()),
            );
        }
        v
    }
}

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("scan_roots", &self.scan_roots)
            .field("include_unknown_executables", &self.include_unknown_executables)
            .field("github_metadata", &self.github_metadata)
            .field("github_only", &self.github_only)
            .field("include_other_git", &self.include_other_git)
            .field("include_local_apps", &self.include_local_apps)
            .field("theme", &self.theme)
            .field("accent", &self.accent)
            .field("skin", &self.skin)
            .field("watch", &self.watch)
            .field("bind", &self.bind)
            .field("download_dir", &self.download_dir)
            .field(
                "github_token",
                &if self.github_token.is_empty() {
                    ""
                } else {
                    "[redacted]"
                },
            )
            .finish()
    }
}

/// `gitdock serve` only accepts loopback hosts.
pub fn is_loopback_bind(bind: &str) -> bool {
    let bind = bind.trim();
    let host = if let Some(rest) = bind.strip_prefix('[') {
        rest.split(']').next().unwrap_or("")
    } else {
        bind.rsplit_once(':').map(|(h, _)| h).unwrap_or(bind)
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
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

    #[test]
    fn skin_defaults_paper() {
        let cfg: AppConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(cfg.skin, "paper");
        assert_eq!(normalize_skin("Forge"), "forge");
        assert_eq!(normalize_skin("nope"), "paper");
    }

    #[test]
    fn skip_intro_defaults_off_and_survives_old_configs() {
        // A config.json written before this setting existed must still load,
        // and the animation must play for it (skip_intro = false).
        let old: AppConfig = serde_json::from_str("{}").unwrap();
        assert!(!old.skip_intro);
        assert!(!AppConfig::default().skip_intro);
        let skip: AppConfig = serde_json::from_str(r#"{"skip_intro": true}"#).unwrap();
        assert!(skip.skip_intro);
    }

    #[test]
    fn export_public_omits_github_token() {
        let cfg = AppConfig {
            github_token: "ghp_secret_value_do_not_leak".into(),
            ..AppConfig::default()
        };
        let v = cfg.export_public();
        let json = serde_json::to_string(&v).unwrap();
        assert!(!json.contains("ghp_secret_value_do_not_leak"));
        assert!(v.get("github_token").is_none());
        assert!(!json.contains("\"github_token\":"));
        assert_eq!(v["github_token_set"], true);
        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains("ghp_secret_value_do_not_leak"));
        assert!(dbg.contains("[redacted]"));
    }

    #[test]
    fn loopback_bind_only() {
        assert!(is_loopback_bind("127.0.0.1:4781"));
        assert!(is_loopback_bind("localhost:4781"));
        assert!(is_loopback_bind("[::1]:4781"));
        assert!(!is_loopback_bind("0.0.0.0:4781"));
        assert!(!is_loopback_bind("192.168.1.2:4781"));
    }

    #[test]
    fn github_only_defaults_true() {
        let cfg: AppConfig = serde_json::from_str("{}").unwrap();
        assert!(cfg.github_only);
        assert!(!cfg.include_other_git);
        assert!(!cfg.include_local_apps);
        assert!(AppConfig::default().github_only);
        assert!(!AppConfig::default().include_other_git);
    }
}
