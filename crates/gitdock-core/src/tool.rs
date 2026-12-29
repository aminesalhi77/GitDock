use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolKind {
    Repo,
    Appimage,
    Script,
    Binary,
    DesktopEntry,
}

impl ToolKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Repo => "repo",
            Self::Appimage => "appimage",
            Self::Script => "script",
            Self::Binary => "binary",
            Self::DesktopEntry => "desktop-entry",
        }
    }
}

impl std::fmt::Display for ToolKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    Gui,
    Terminal,
}

impl LaunchMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gui => "gui",
            Self::Terminal => "terminal",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: ToolKind,
    pub github_owner: Option<String>,
    pub github_repo: Option<String>,
    pub remote_url: Option<String>,
    pub description: Option<String>,
    pub icon_path: Option<String>,
    pub launch_command: String,
    pub launch_mode: LaunchMode,
    pub confidence_score: f64,
    pub trusted: bool,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub last_seen: String,
    pub source_scan_root: String,
}

impl Tool {
    pub fn github_url(&self) -> Option<String> {
        match (&self.github_owner, &self.github_repo) {
            (Some(o), Some(r)) => Some(format!("https://github.com/{o}/{r}")),
            _ => self.remote_url.clone(),
        }
    }

    pub fn is_low_confidence(&self) -> bool {
        self.confidence_score < 0.4
    }
}

pub const CONFIDENCE_HIGH_GIT: f64 = 0.95;
pub const CONFIDENCE_HIGH_APPIMAGE: f64 = 0.92;
pub const CONFIDENCE_HIGH_DESKTOP: f64 = 0.90;
pub const CONFIDENCE_HIGH_RELEASE: f64 = 0.85;
pub const CONFIDENCE_MED_MANIFEST: f64 = 0.65;
pub const CONFIDENCE_MED_BUILD: f64 = 0.60;
pub const CONFIDENCE_MED_SCRIPT: f64 = 0.62;
pub const CONFIDENCE_LOW: f64 = 0.25;
