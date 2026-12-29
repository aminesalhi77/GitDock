use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::{gitdock_data_dir, index_path};
use crate::time::now_iso8601;
use crate::tool::Tool;

/// JSON document store with SQLite-like upsert/prune/override semantics.
/// See DECISIONS.md: crates.io is unreachable, so rusqlite is not vendored.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToolIndex {
    pub version: u32,
    pub last_scan: Option<String>,
    pub tools: Vec<Tool>,
    #[serde(default)]
    pub overrides: HashMap<String, UserOverride>,
    #[serde(default)]
    pub forgotten: Vec<String>,
}

const SYSTEM_TAGS: &[&str] = &[
    "repo",
    "github",
    "appimage",
    "script",
    "cli",
    "untrusted",
    "unknown",
    "release",
    "make",
    "rust",
    "python",
    "node",
    "go",
    "shell",
    "binary",
    "desktop-entry",
    "needs-update",
    "app",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserOverride {
    pub favorite: Option<bool>,
    pub trusted: Option<bool>,
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub env_vars: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default)]
    pub custom_tags: Option<Vec<String>>,
}

impl ToolIndex {
    pub fn load() -> Result<Self> {
        Self::load_from(&index_path())
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self {
                version: 1,
                ..Self::default()
            });
        }
        let text = fs::read_to_string(path)?;
        let idx: Self = serde_json::from_str(&text)?;
        Ok(idx)
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&index_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, data)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    /// Upsert scanned tools by stable id. Preserves user overrides. Skips forgotten ids.
    pub fn upsert_scanned(&mut self, scanned: Vec<Tool>) {
        let forgotten: std::collections::HashSet<&str> =
            self.forgotten.iter().map(String::as_str).collect();
        let mut tools = Vec::new();
        for mut tool in scanned {
            if forgotten.contains(tool.id.as_str()) {
                continue;
            }
            if let Some(over) = self.overrides.get(&tool.id) {
                apply_override(&mut tool, over);
            }
            tools.push(tool);
        }
        self.tools = tools;
        self.last_scan = Some(now_iso8601());
    }

    pub fn prune_missing(&mut self) -> usize {
        let before = self.tools.len();
        self.tools.retain(|t| PathBuf::from(&t.path).exists());
        before - self.tools.len()
    }

    pub fn set_favorite(&mut self, id: &str, favorite: bool) -> bool {
        let over = self.overrides.entry(id.to_string()).or_default();
        over.favorite = Some(favorite);
        if let Some(tool) = self.tools.iter_mut().find(|t| t.id == id) {
            tool.favorite = favorite;
            true
        } else {
            false
        }
    }

    pub fn set_trusted(&mut self, id: &str, trusted: bool) -> bool {
        let over = self.overrides.entry(id.to_string()).or_default();
        over.trusted = Some(trusted);
        if let Some(tool) = self.tools.iter_mut().find(|t| t.id == id) {
            tool.trusted = trusted;
            true
        } else {
            false
        }
    }

    pub fn set_tags(&mut self, id: &str, tags: Vec<String>) -> bool {
        let over = self.overrides.entry(id.to_string()).or_default();
        over.tags = Some(tags.clone());
        if let Some(tool) = self.tools.iter_mut().find(|t| t.id == id) {
            for t in tags {
                if !tool.tags.iter().any(|x| x == &t) {
                    tool.tags.push(t);
                }
            }
            true
        } else {
            false
        }
    }

    pub fn set_custom_tags(&mut self, id: &str, tags: Vec<String>) -> bool {
        let cleaned = normalize_custom_tags(tags);
        let over = self.overrides.entry(id.to_string()).or_default();
        let previous = over.custom_tags.clone().unwrap_or_default();
        over.custom_tags = Some(cleaned.clone());
        if let Some(tool) = self.tools.iter_mut().find(|t| t.id == id) {
            tool.tags.retain(|t| !previous.iter().any(|p| p == t));
            tool.custom_tags = cleaned.clone();
            for t in cleaned {
                if !tool.tags.iter().any(|x| x == &t) {
                    tool.tags.push(t);
                }
            }
            true
        } else {
            false
        }
    }

    pub fn set_launch_opts(
        &mut self,
        id: &str,
        working_dir: Option<String>,
        env_vars: std::collections::BTreeMap<String, String>,
    ) -> bool {
        let over = self.overrides.entry(id.to_string()).or_default();
        over.working_dir = working_dir.clone();
        over.env_vars = Some(env_vars.clone());
        if let Some(tool) = self.tools.iter_mut().find(|t| t.id == id) {
            tool.working_dir = working_dir.filter(|s| !s.is_empty());
            tool.env_vars = env_vars;
            true
        } else {
            false
        }
    }

    pub fn forget(&mut self, id: &str) -> bool {
        let before = self.tools.len();
        self.tools.retain(|t| t.id != id);
        if !self.forgotten.iter().any(|f| f == id) {
            self.forgotten.push(id.to_string());
        }
        self.overrides.remove(id);
        before != self.tools.len()
    }

    pub fn get(&self, id: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.id == id)
    }

    pub fn data_dir() -> PathBuf {
        gitdock_data_dir()
    }
}

pub(crate) fn apply_override(tool: &mut Tool, over: &UserOverride) {
    if let Some(f) = over.favorite {
        tool.favorite = f;
    }
    if let Some(t) = over.trusted {
        tool.trusted = t;
    }
    if let Some(tags) = &over.tags {
        for t in tags {
            if !tool.tags.iter().any(|x| x == t) {
                tool.tags.push(t.clone());
            }
        }
    }
    if let Some(wd) = &over.working_dir {
        tool.working_dir = if wd.is_empty() { None } else { Some(wd.clone()) };
    }
    if let Some(env) = &over.env_vars {
        tool.env_vars = env.clone();
    }
    if let Some(ct) = &over.custom_tags {
        tool.custom_tags = ct.clone();
        for t in ct {
            if !tool.tags.iter().any(|x| x == t) {
                tool.tags.push(t.clone());
            }
        }
    }
}

pub fn normalize_tag(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    if s.is_empty() || s.len() > 32 {
        return None;
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    if SYSTEM_TAGS.contains(&s.as_str()) {
        return None;
    }
    Some(s)
}

fn normalize_custom_tags(tags: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for t in tags {
        if let Some(n) = normalize_tag(&t) {
            if !out.iter().any(|x| x == &n) {
                out.push(n);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, ToolKind};

    fn sample(id: &str, path: &str) -> Tool {
        Tool {
            id: id.into(),
            name: id.into(),
            path: path.into(),
            kind: ToolKind::Repo,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: None,
            icon_path: None,
            launch_command: String::new(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.9,
            trusted: true,
            favorite: false,
            tags: vec![],
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/tmp".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn upsert_preserves_favorite() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        idx.set_favorite("a", true);
        let mut again = sample("a", "/tmp");
        again.last_seen = "2021-01-01T00:00:00Z".into();
        idx.upsert_scanned(vec![again]);
        assert!(idx.get("a").unwrap().favorite);
        assert_eq!(idx.get("a").unwrap().last_seen, "2021-01-01T00:00:00Z");
    }

    #[test]
    fn launch_opts_round_trip() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        let mut env = std::collections::BTreeMap::new();
        env.insert("FOO".into(), "bar".into());
        assert!(idx.set_launch_opts("a", Some("/work".into()), env.clone()));
        let t = idx.get("a").unwrap();
        assert_eq!(t.working_dir.as_deref(), Some("/work"));
        assert_eq!(t.env_vars.get("FOO").map(String::as_str), Some("bar"));
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        let t = idx.get("a").unwrap();
        assert_eq!(t.working_dir.as_deref(), Some("/work"));
        assert_eq!(t.env_vars.get("FOO").map(String::as_str), Some("bar"));
    }

    #[test]
    fn custom_tags_persist_across_upsert() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        assert!(idx.set_custom_tags("a", vec!["Work".into(), "lab".into(), "rust".into()]));
        let t = idx.get("a").unwrap();
        assert!(t.custom_tags.contains(&"work".into()));
        assert!(t.custom_tags.contains(&"lab".into()));
        assert!(!t.custom_tags.iter().any(|x| x == "rust"));
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        let t = idx.get("a").unwrap();
        assert!(t.custom_tags.contains(&"work".into()));
        assert!(t.tags.iter().any(|x| x == "work"));
    }

    #[test]
    fn prune_drops_missing_paths() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("gitdock-prune-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        let keep = dir.join("keep");
        fs::write(&keep, b"ok").unwrap();
        idx.upsert_scanned(vec![
            sample("keep", &keep.to_string_lossy()),
            sample("gone", "/tmp/gitdock-no-such-tool-path"),
        ]);
        let n = idx.prune_missing();
        assert_eq!(n, 1);
        assert!(idx.get("keep").is_some());
        assert!(idx.get("gone").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn forget_skips_rescan() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        assert!(idx.forget("a"));
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        assert!(idx.get("a").is_none());
    }
}
