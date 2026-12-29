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
    /// Relinks moved GitHub clones by `github_key`. Downloaded tools that still exist
    /// on disk are kept. Missing GitHub links are flagged, not deleted.
    pub fn upsert_scanned(&mut self, scanned: Vec<Tool>) {
        let forgotten: std::collections::HashSet<String> =
            self.forgotten.iter().cloned().collect();
        let old_by_key: HashMap<String, Tool> = {
            let mut m = HashMap::new();
            for t in &self.tools {
                if let Some(k) = t.github_key() {
                    m.entry(k).or_insert_with(|| t.clone());
                }
            }
            m
        };
        let mut tools = Vec::new();
        let mut relinked_old: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for mut tool in scanned {
            if forgotten.contains(&tool.id) {
                continue;
            }
            if let Some(old) = self.tools.iter().find(|t| t.id == tool.id) {
                if remotes_differ(old, &tool) {
                    tool.trusted = false;
                    if !tool.tags.iter().any(|t| t == "remote-mismatch") {
                        tool.tags.push("remote-mismatch".into());
                    }
                }
            }
            if let Some(k) = tool.github_key() {
                if let Some(old) = old_by_key.get(&k) {
                    if old.id != tool.id && !PathBuf::from(&old.path).exists() {
                        if let Some(over) = self.overrides.remove(&old.id) {
                            self.overrides.insert(tool.id.clone(), over.clone());
                            apply_override(&mut tool, &over);
                        }
                        tool.favorite = old.favorite || tool.favorite;
                        if !old.trusted {
                            tool.trusted = false;
                        }
                        relinked_old.insert(old.id.clone());
                    }
                }
            }
            if let Some(over) = self.overrides.get(&tool.id) {
                apply_override(&mut tool, over);
            }
            tool.missing_on_disk = false;
            tool.missing_since = None;
            tools.push(tool);
        }
        let scanned_ids: std::collections::HashSet<String> =
            tools.iter().map(|t| t.id.clone()).collect();
        let scanned_keys: std::collections::HashSet<String> = tools
            .iter()
            .filter_map(|t| t.github_key())
            .collect();
        let now = now_iso8601();
        for existing in &self.tools {
            if scanned_ids.contains(&existing.id)
                || forgotten.contains(&existing.id)
                || relinked_old.contains(&existing.id)
            {
                continue;
            }
            if existing
                .github_key()
                .is_some_and(|k| scanned_keys.contains(&k))
                && !PathBuf::from(&existing.path).exists()
            {
                continue;
            }
            if existing.tags.iter().any(|t| t == "downloaded")
                && PathBuf::from(&existing.path).exists()
            {
                tools.push(existing.clone());
                continue;
            }
            if existing.has_github_provenance() && !PathBuf::from(&existing.path).exists() {
                let mut t = existing.clone();
                if !t.missing_on_disk {
                    t.missing_since = Some(now.clone());
                }
                t.missing_on_disk = true;
                tools.push(t);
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
        let now = now_iso8601();
        for t in &mut self.tools {
            let exists = PathBuf::from(&t.path).exists();
            if exists {
                t.missing_on_disk = false;
                t.missing_since = None;
                continue;
            }
            let keep_link = t.has_github_provenance()
                || t.tags.iter().any(|x| x == "downloaded");
            if keep_link {
                if !t.missing_on_disk {
                    t.missing_since = Some(now.clone());
                }
                t.missing_on_disk = true;
            }
        }
        self.tools.retain(|t| {
            PathBuf::from(&t.path).exists()
                || (t.missing_on_disk
                    && (t.has_github_provenance() || t.tags.iter().any(|x| x == "downloaded")))
        });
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

fn remotes_differ(old: &Tool, new: &Tool) -> bool {
    match (old.github_key(), new.github_key()) {
        (Some(a), Some(b)) => a != b,
        _ => false,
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

    #[test]
    fn relink_moved_github_clone_keeps_favorite() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let mut old = sample("old", "/tmp/gitdock-relink-missing/old");
        old.github_owner = Some("acme".into());
        old.github_repo = Some("hello".into());
        old.favorite = true;
        idx.upsert_scanned(vec![old]);
        idx.set_favorite("old", true);
        let mut moved = sample("new", "/tmp/gitdock-relink-missing/new");
        moved.github_owner = Some("acme".into());
        moved.github_repo = Some("hello".into());
        idx.upsert_scanned(vec![moved]);
        assert!(idx.get("old").is_none());
        let got = idx.get("new").expect("relinked");
        assert!(got.favorite);
        assert!(!got.missing_on_disk);
    }

    #[test]
    fn missing_github_link_is_flagged_not_dropped() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let mut t = sample("gone", "/tmp/gitdock-never-exists-xyz");
        t.github_owner = Some("acme".into());
        t.github_repo = Some("hello".into());
        t.tags = vec!["github".into()];
        idx.insert_tool(t);
        idx.prune_missing();
        let got = idx.get("gone").expect("kept");
        assert!(got.missing_on_disk);
        assert!(got.missing_since.is_some());
    }

    #[test]
    fn remote_mismatch_marks_untrusted() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let dir = std::env::temp_dir().join("gitdock-mismatch");
        let _ = fs::create_dir_all(&dir);
        let mut a = sample("a", &dir.to_string_lossy());
        a.github_owner = Some("acme".into());
        a.github_repo = Some("hello".into());
        idx.upsert_scanned(vec![a]);
        let mut b = sample("a", &dir.to_string_lossy());
        b.github_owner = Some("other".into());
        b.github_repo = Some("fork".into());
        idx.upsert_scanned(vec![b]);
        let got = idx.get("a").unwrap();
        assert!(!got.trusted);
        assert!(got.tags.iter().any(|t| t == "remote-mismatch"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn github_only_rescan_drops_stale_local_rows() {
        let mut idx = ToolIndex {
            version: 1,
            ..ToolIndex::default()
        };
        let dir = std::env::temp_dir().join("gitdock-stale-local");
        let _ = fs::create_dir_all(&dir);
        let local = sample("localbin", &dir.to_string_lossy());
        let mut gh = sample("repo", &dir.to_string_lossy());
        gh.github_owner = Some("acme".into());
        gh.github_repo = Some("hello".into());
        gh.tags = vec!["github".into()];
        idx.upsert_scanned(vec![local, gh.clone()]);
        assert!(idx.get("localbin").is_some());
        idx.upsert_scanned(vec![gh]);
        assert!(idx.get("localbin").is_none());
        assert!(idx.get("repo").is_some());
        let _ = fs::remove_dir_all(&dir);
    }
}
