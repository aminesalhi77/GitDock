use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ToolKind {
    Repo,
    Appimage,
    Script,
    #[default]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    #[default]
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

/// Language / runtime used for fallback icons and pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Runtime {
    Rust,
    Python,
    Node,
    Go,
    Godot,
    Shell,
    Appimage,
    DesktopEntry,
    #[default]
    Binary,
}

impl Runtime {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Python => "python",
            Self::Node => "node",
            Self::Go => "go",
            Self::Godot => "godot",
            Self::Shell => "shell",
            Self::Appimage => "appimage",
            Self::DesktopEntry => "desktop-entry",
            Self::Binary => "binary",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Python => "Python",
            Self::Node => "Node",
            Self::Go => "Go",
            Self::Godot => "Godot",
            Self::Shell => "Shell",
            Self::Appimage => "AppImage",
            Self::DesktopEntry => "Desktop",
            Self::Binary => "CLI",
        }
    }
}

impl std::fmt::Display for Runtime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How GitDock should treat Launch for this tool. Stored on the index record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum RunIntent {
    #[default]
    Unknown,
    Inspect,
    GuiGame,
    DevServer,
    Cli,
    DocsOnly,
    OpenProject,
}

impl RunIntent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Inspect => "inspect",
            Self::GuiGame => "gui-game",
            Self::DevServer => "dev-server",
            Self::Cli => "cli",
            Self::DocsOnly => "docs-only",
            Self::OpenProject => "open-project",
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
    #[serde(default)]
    pub runtime: Runtime,
    /// Number of indexed tools that share the same GitHub owner/repo. 1 = unique.
    #[serde(default = "default_clone_count")]
    pub clone_count: u32,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub env_vars: BTreeMap<String, String>,
    #[serde(default)]
    pub intent: RunIntent,
    #[serde(default)]
    pub caveat: Option<String>,
    /// Read-only evidence for the run plan (paths + notes). Never includes file contents.
    #[serde(default)]
    pub citations: Vec<Citation>,
    /// `cli` | `gui` | `game` | `web` | `library` | `docs`
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub framework: Option<String>,
    #[serde(default)]
    pub entry_path: Option<String>,
    /// `ready` | `missing-runtime` | `inspect`
    #[serde(default)]
    pub plan_status: String,
    #[serde(default)]
    pub host_needs: Vec<HostNeed>,
    /// `git_origin` | `manifest_url` | `download_record` | `manual`
    #[serde(default)]
    pub provenance_kind: String,
    /// True when a saved GitHub/download link is not on disk this scan.
    #[serde(default)]
    pub missing_on_disk: bool,
    #[serde(default)]
    pub missing_since: Option<String>,
}

/// Host tool required by the run plan (PATH / Flatpak presence only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HostNeed {
    pub name: String,
    pub found: bool,
}

/// Deterministic evidence that produced a run plan. No file bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Citation {
    pub kind: String,
    #[serde(default)]
    pub path: Option<String>,
    pub note: String,
}

fn default_clone_count() -> u32 {
    1
}

impl Default for Tool {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            path: String::new(),
            kind: ToolKind::Binary,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: None,
            icon_path: None,
            launch_command: String::new(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.0,
            trusted: true,
            favorite: false,
            tags: Vec::new(),
            last_seen: String::new(),
            source_scan_root: String::new(),
            runtime: Runtime::Binary,
            clone_count: 1,
            working_dir: None,
            env_vars: BTreeMap::new(),
            intent: RunIntent::Unknown,
            caveat: None,
            citations: Vec::new(),
            role: String::new(),
            framework: None,
            entry_path: None,
            plan_status: String::new(),
            host_needs: Vec::new(),
            provenance_kind: String::new(),
            missing_on_disk: false,
            missing_since: None,
        }
    }
}

impl Tool {
    pub fn github_url(&self) -> Option<String> {
        match (&self.github_owner, &self.github_repo) {
            (Some(o), Some(r)) => Some(format!("https://github.com/{o}/{r}")),
            _ => self.remote_url.clone(),
        }
    }

    pub fn github_key(&self) -> Option<String> {
        match (&self.github_owner, &self.github_repo) {
            (Some(o), Some(r)) if !o.is_empty() && !r.is_empty() => Some(format!("{o}/{r}")),
            _ => self
                .remote_url
                .as_deref()
                .and_then(crate::git::parse_github_remote)
                .map(|(o, r)| format!("{o}/{r}")),
        }
    }

    pub fn is_low_confidence(&self) -> bool {
        self.confidence_score < 0.4
    }

    /// Git origin, README/manifest GitHub URL, or a Discover download record.
    pub fn has_github_provenance(&self) -> bool {
        if self.github_key().is_some() {
            return true;
        }
        if self
            .remote_url
            .as_deref()
            .is_some_and(|u| u.to_ascii_lowercase().contains("github.com"))
        {
            return true;
        }
        self.tags
            .iter()
            .any(|t| t == "github" || t == "downloaded")
    }
}

/// Infer runtime from kind, shebang, and sibling manifests. Read-only.
pub fn detect_runtime(kind: ToolKind, path: &Path) -> Runtime {
    match kind {
        ToolKind::Appimage => return Runtime::Appimage,
        ToolKind::DesktopEntry => return Runtime::DesktopEntry,
        _ => {}
    }
    let dir = if path.is_dir() {
        path
    } else {
        path.parent().unwrap_or(path)
    };
    if dir.join("Cargo.toml").is_file() {
        return Runtime::Rust;
    }
    if dir.join("go.mod").is_file() {
        return Runtime::Go;
    }
    if dir.join("project.godot").is_file() {
        return Runtime::Godot;
    }
    if dir.join("package.json").is_file() {
        return Runtime::Node;
    }
    if dir.join("pyproject.toml").is_file()
        || dir.join("requirements.txt").is_file()
        || dir.join("setup.py").is_file()
    {
        return Runtime::Python;
    }
    if kind == ToolKind::Script {
        if let Some(rt) = runtime_from_shebang(path) {
            return rt;
        }
        return Runtime::Shell;
    }
    Runtime::Binary
}

pub fn runtime_from_shebang(path: &Path) -> Option<Runtime> {
    use std::fs::File;
    use std::io::Read;
    let mut buf = [0u8; 160];
    let mut f = File::open(path).ok()?;
    let n = f.read(&mut buf).ok()?;
    let text = std::str::from_utf8(&buf[..n]).ok()?;
    let line = text.lines().next()?.trim();
    if !line.starts_with("#!") {
        return None;
    }
    let lower = line.to_ascii_lowercase();
    if lower.contains("python") {
        Some(Runtime::Python)
    } else if lower.contains("node") || lower.contains("nodejs") {
        Some(Runtime::Node)
    } else {
        Some(Runtime::Shell)
    }
}

/// Count high-confidence git clones that share `github_owner/github_repo`.
/// README/manifest mentions, forks with a different owner, and medium-confidence
/// hits do not inflate the clone badge.
pub fn mark_duplicates(tools: &mut [Tool]) {
    use std::collections::HashMap;
    let mut counts: HashMap<String, u32> = HashMap::new();
    for t in tools.iter() {
        if t.kind != ToolKind::Repo {
            continue;
        }
        if t.confidence_score + 0.001 < CONFIDENCE_HIGH_GIT {
            continue;
        }
        if let Some(key) = t.github_key() {
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    for t in tools.iter_mut() {
        t.clone_count = if t.kind == ToolKind::Repo
            && t.confidence_score + 0.001 >= CONFIDENCE_HIGH_GIT
        {
            t.github_key()
                .and_then(|k| counts.get(&k).copied())
                .unwrap_or(1)
        } else {
            1
        };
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn tmp() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("gitdock-runtime-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn runtime_from_cargo_toml() {
        let dir = tmp();
        fs::write(dir.join("Cargo.toml"), "[package]\nname=\"x\"\n").unwrap();
        assert_eq!(detect_runtime(ToolKind::Repo, &dir), Runtime::Rust);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn runtime_from_godot_project() {
        let dir = tmp();
        fs::write(dir.join("project.godot"), "config_version=5\n").unwrap();
        assert_eq!(detect_runtime(ToolKind::Repo, &dir), Runtime::Godot);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn runtime_from_python_shebang() {
        let dir = tmp();
        let p = dir.join("run");
        fs::write(&p, "#!/usr/bin/env python3\nprint(1)\n").unwrap();
        assert_eq!(runtime_from_shebang(&p), Some(Runtime::Python));
        assert_eq!(detect_runtime(ToolKind::Script, &p), Runtime::Python);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn github_provenance_origin_download_or_remote() {
        let repo = Tool {
            github_owner: Some("acme".into()),
            github_repo: Some("hello".into()),
            ..Tool::default()
        };
        assert!(repo.has_github_provenance());
        let remote = Tool {
            remote_url: Some("https://github.com/acme/hello.git".into()),
            ..Tool::default()
        };
        assert!(remote.has_github_provenance());
        let downloaded = Tool {
            tags: vec!["downloaded".into()],
            ..Tool::default()
        };
        assert!(downloaded.has_github_provenance());
        let local = Tool {
            path: "/usr/bin/ls".into(),
            ..Tool::default()
        };
        assert!(!local.has_github_provenance());
    }

    #[test]
    fn duplicate_grouping_by_github_key() {
        let a = Tool {
            id: "a".into(),
            name: "a".into(),
            path: "/tmp/a".into(),
            kind: ToolKind::Repo,
            github_owner: Some("acme".into()),
            github_repo: Some("hello".into()),
            confidence_score: CONFIDENCE_HIGH_GIT,
            ..Tool::default()
        };
        let b = Tool {
            id: "b".into(),
            name: "b".into(),
            path: "/opt/a".into(),
            kind: ToolKind::Repo,
            github_owner: Some("acme".into()),
            github_repo: Some("hello".into()),
            confidence_score: CONFIDENCE_HIGH_GIT,
            ..Tool::default()
        };
        let c = Tool {
            id: "c".into(),
            name: "c".into(),
            path: "/tmp/c".into(),
            kind: ToolKind::Repo,
            github_owner: Some("acme".into()),
            github_repo: Some("other".into()),
            confidence_score: CONFIDENCE_HIGH_GIT,
            ..Tool::default()
        };
        let mentioned = Tool {
            id: "d".into(),
            name: "vendored mention".into(),
            path: "/tmp/vendor-note".into(),
            kind: ToolKind::Repo,
            github_owner: Some("acme".into()),
            github_repo: Some("hello".into()),
            confidence_score: CONFIDENCE_MED_MANIFEST,
            ..Tool::default()
        };
        let mut tools = vec![a, b, c, mentioned];
        mark_duplicates(&mut tools);
        assert_eq!(tools[0].clone_count, 2);
        assert_eq!(tools[1].clone_count, 2);
        assert_eq!(tools[2].clone_count, 1);
        assert_eq!(tools[3].clone_count, 1);
        let mut extra = tools[0].clone();
        extra.id = "bin".into();
        extra.kind = ToolKind::Binary;
        let mut mixed = vec![tools[0].clone(), extra];
        mark_duplicates(&mut mixed);
        assert_eq!(mixed[1].clone_count, 1);
    }
}
