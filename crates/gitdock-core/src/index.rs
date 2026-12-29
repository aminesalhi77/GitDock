use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::{gitdock_data_dir, index_path};
use crate::time::now_iso8601;
use crate::tool::Tool;

/// In-memory index. Persistence is SQLite via [`crate::store::Store`]
/// (`gitdock.sqlite` under the data dir). `save_to` still writes JSON for tests.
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserOverride {
    pub favorite: Option<bool>,
    pub trusted: Option<bool>,
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub env_vars: Option<std::collections::BTreeMap<String, String>>,
}

impl ToolIndex {
    pub fn load() -> Result<Self> {
        let db = crate::paths::db_path();
        match crate::store::Store::open(&db) {
            Ok(store) => {
                let idx = store.load_index()?;
                if idx.tools.is_empty() {
                    let json = index_path();
                    if json.exists() {
                        let legacy = Self::load_from(&json)?;
                        if !legacy.tools.is_empty() {
                            let mut store = store;
                            store.replace_index(&legacy)?;
                            return Ok(legacy);
                        }
                    }
                }
                Ok(idx)
            }
            Err(e) => {
                let json = index_path();
                if json.exists() {
                    Self::load_from(&json)
                } else {
                    Err(e)
                }
            }
        }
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
        let mut store = crate::store::Store::open(&crate::paths::db_path())?;
        store.replace_index(self)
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
    /// Downloaded (Discover) tools that still exist on disk are kept across scans.
    pub fn upsert_scanned(&mut self, scanned: Vec<Tool>) {
        let forgotten: std::collections::HashSet<String> =
            self.forgotten.iter().cloned().collect();
        let mut tools = Vec::new();
        for mut tool in scanned {
            if forgotten.contains(&tool.id) {
                continue;
            }
            if let Some(over) = self.overrides.get(&tool.id) {
                apply_override(&mut tool, over);
            }
            tools.push(tool);
        }
        let scanned_ids: std::collections::HashSet<String> =
            tools.iter().map(|t| t.id.clone()).collect();
        for existing in &self.tools {
            if scanned_ids.contains(&existing.id) || forgotten.contains(&existing.id) {
                continue;
            }
            if existing.tags.iter().any(|t| t == "downloaded")
                && PathBuf::from(&existing.path).exists()
            {
                tools.push(existing.clone());
            }
        }
        self.tools = tools;
        self.last_scan = Some(now_iso8601());
    }

    pub fn insert_tool(&mut self, mut tool: Tool) {
        if let Some(over) = self.overrides.get(&tool.id) {
            apply_override(&mut tool, over);
        }
        if let Some(slot) = self.tools.iter_mut().find(|t| t.id == tool.id) {
            *slot = tool;
        } else {
            self.tools.push(tool);
        }
    }

    pub fn prune_missing(&mut self) {
        self.tools.retain(|t| PathBuf::from(&t.path).exists());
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
            tool.tags = tags;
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

fn apply_override(tool: &mut Tool, over: &UserOverride) {
    if let Some(f) = over.favorite {
        tool.favorite = f;
    }
    if let Some(t) = over.trusted {
        tool.trusted = t;
    }
    if let Some(tags) = &over.tags {
        tool.tags = tags.clone();
    }
    if let Some(wd) = &over.working_dir {
        tool.working_dir = if wd.is_empty() { None } else { Some(wd.clone()) };
    }
    if let Some(env) = &over.env_vars {
        tool.env_vars = env.clone();
    }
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
    fn downloaded_survives_rescan() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let dir = std::env::temp_dir().join("gitdock-dl-keep");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("kept.bin");
        fs::write(&path, b"x").unwrap();
        let mut t = sample("dl1", &path.to_string_lossy());
        t.tags = vec!["downloaded".into()];
        idx.insert_tool(t);
        idx.upsert_scanned(vec![sample("a", "/tmp")]);
        assert!(idx.get("dl1").is_some());
        assert!(idx.get("a").is_some());
        let _ = fs::remove_file(&path);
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
