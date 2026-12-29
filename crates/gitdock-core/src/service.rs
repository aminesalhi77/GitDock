use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::desktop::create_desktop_icon;
use crate::error::{Error, Result};
use crate::catalog::{catalog_from_json, catalog_to_json, export_catalog, import_catalog, ImportReport};
use crate::github::{refresh_repo, CachedRepo, GithubCache};
use crate::index::ToolIndex;
use crate::launch::{
    launch, open_folder, open_in_editor, open_readme_or_github, open_url, repo_has_remote_updates,
};
use crate::scan::{scan, ScanOptions};
use crate::tool::{mark_duplicates, LaunchMode, Tool, ToolKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatus {
    pub status: String,
    pub message: String,
    pub found: usize,
    #[serde(default)]
    pub roots: Vec<String>,
    #[serde(default)]
    pub error: Option<String>,
}

impl Default for ScanStatus {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            message: "Ready".into(),
            found: 0,
            roots: Vec::new(),
            error: None,
        }
    }
}

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub index: Mutex<ToolIndex>,
    scan: Mutex<ScanStatus>,
    scanning: Mutex<bool>,
}

impl AppState {
    pub fn load() -> Self {
        let config = AppConfig::load().unwrap_or_default();
        let index = ToolIndex::load().unwrap_or_default();
        let found = index.tools.len();
        let roots: Vec<String> = config
            .scan_roots_or_default()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let scan = if found > 0 {
            ScanStatus {
                status: "done".into(),
                message: format!("Found {found} tools"),
                found,
                roots,
                error: None,
            }
        } else {
            ScanStatus {
                status: "idle".into(),
                message: "Ready".into(),
                found: 0,
                roots,
                error: None,
            }
        };
        Self {
            config: Mutex::new(config),
            index: Mutex::new(index),
            scan: Mutex::new(scan),
            scanning: Mutex::new(false),
        }
    }

    pub fn status(&self) -> ScanStatus {
        let mut s = self.scan.lock().unwrap().clone();
        if s.roots.is_empty() {
            s.roots = self.effective_roots();
        }
        s
    }

    pub fn list_tools(&self, q: &str, filter: &str) -> Vec<Tool> {
        let idx = self.index.lock().unwrap();
        let mut tools = idx.tools.clone();
        mark_duplicates(&mut tools);
        filter_tools(&tools, q, filter)
    }

    pub fn effective_roots(&self) -> Vec<String> {
        self.config
            .lock()
            .unwrap()
            .scan_roots_or_default()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    /// Mark scanning synchronously so the UI never observes a stale "idle"/"Ready"
    /// while the worker thread is still starting.
    fn begin_scan(&self) -> bool {
        let mut flag = self.scanning.lock().unwrap();
        if *flag {
            return false;
        }
        *flag = true;
        drop(flag);
        let roots = self.effective_roots();
        let mut s = self.scan.lock().unwrap();
        s.status = "scanning".into();
        s.message = "Scanning…".into();
        s.error = None;
        s.roots = roots;
        true
    }

    pub fn start_scan(self: &Arc<Self>) {
        if !self.begin_scan() {
            return;
        }
        let st = Arc::clone(self);
        thread::spawn(move || st.run_scan());
    }

    pub fn scan_blocking(&self) {
        if !self.begin_scan() {
            return;
        }
        self.run_scan();
    }

    fn run_scan(&self) {
        let (roots, include, github_meta) = {
            let cfg = self.config.lock().unwrap();
            (
                cfg.scan_roots_or_default(),
                cfg.include_unknown_executables,
                cfg.github_metadata,
            )
        };
        let opts = ScanOptions {
            roots,
            include_unknown_executables: include,
            ..ScanOptions::default()
        };
        let mut tools = scan(&opts);
        if github_meta {
            enrich_github(&mut tools, false);
        }
        let found = tools.len();
        {
            let mut idx = self.index.lock().unwrap();
            idx.upsert_scanned(tools);
            idx.prune_missing();
            if let Err(e) = idx.save() {
                let mut s = self.scan.lock().unwrap();
                s.status = "error".into();
                s.message = format!("scan save failed: {e}");
                s.error = Some(e.to_string());
                *self.scanning.lock().unwrap() = false;
                return;
            }
        }
        {
            let mut s = self.scan.lock().unwrap();
            s.status = "done".into();
            s.message = format!("Found {found} tools");
            s.found = found;
            s.error = None;
        }
        *self.scanning.lock().unwrap() = false;
    }

    pub fn launch_id(&self, id: &str, confirm: bool) -> Result<()> {
        let tool = self
            .index
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| Error::new("unknown tool"))?;
        launch(&tool, confirm)?;
        if !tool.trusted && confirm {
            let mut idx = self.index.lock().unwrap();
            idx.set_trusted(id, true);
            let _ = idx.save();
        }
        Ok(())
    }

    pub fn pin_id(&self, id: &str) -> Result<PathBuf> {
        let tool = self
            .index
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| Error::new("unknown tool"))?;
        create_desktop_icon(&tool, true)
    }

    pub fn set_favorite(&self, id: &str, favorite: Option<bool>) -> Result<bool> {
        let mut idx = self.index.lock().unwrap();
        let next = favorite.unwrap_or_else(|| idx.get(id).map(|t| !t.favorite).unwrap_or(true));
        if idx.set_favorite(id, next) {
            let _ = idx.save();
            Ok(next)
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn set_trusted(&self, id: &str, trusted: bool) -> Result<bool> {
        let mut idx = self.index.lock().unwrap();
        if idx.set_trusted(id, trusted) {
            let _ = idx.save();
            Ok(trusted)
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn forget(&self, id: &str) -> Result<()> {
        let mut idx = self.index.lock().unwrap();
        if idx.forget(id) {
            let _ = idx.save();
            Ok(())
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn open_folder_id(&self, id: &str) -> Result<()> {
        let tool = self.tool(id)?;
        open_folder(&tool)
    }

    pub fn open_readme_id(&self, id: &str) -> Result<()> {
        let tool = self.tool(id)?;
        open_readme_or_github(&tool).map(|_| ())
    }

    pub fn open_github_id(&self, id: &str) -> Result<()> {
        let tool = self.tool(id)?;
        match tool.github_url() {
            Some(u) => open_url(&u),
            None => Err(Error::new("no GitHub URL")),
        }
    }

    pub fn open_editor_id(&self, id: &str) -> Result<()> {
        let tool = self.tool(id)?;
        open_in_editor(&tool)
    }

    pub fn set_launch_opts(
        &self,
        id: &str,
        working_dir: Option<String>,
        env_vars: std::collections::BTreeMap<String, String>,
    ) -> Result<()> {
        let mut idx = self.index.lock().unwrap();
        if idx.set_launch_opts(id, working_dir, env_vars) {
            let _ = idx.save();
            Ok(())
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    /// Optional network check. Never runs scanned binaries; only `git fetch --dry-run`.
    pub fn check_updates(&self) -> Result<usize> {
        let tools = self.index.lock().unwrap().tools.clone();
        let mut marked = 0usize;
        for t in tools {
            let path = PathBuf::from(&t.path);
            let repo = if path.is_dir() && path.join(".git").exists() {
                path
            } else {
                match path.parent() {
                    Some(p) if p.join(".git").exists() => p.to_path_buf(),
                    _ => continue,
                }
            };
            if !repo_has_remote_updates(&repo) {
                continue;
            }
            let mut idx = self.index.lock().unwrap();
            let mut tags = idx.get(&t.id).map(|x| x.tags.clone()).unwrap_or_default();
            if !tags.iter().any(|x| x == "needs-update") {
                tags.push("needs-update".into());
                if idx.set_tags(&t.id, tags) {
                    marked += 1;
                }
            }
        }
        let _ = self.index.lock().unwrap().save();
        Ok(marked)
    }

    pub fn set_custom_tags(&self, id: &str, tags: Vec<String>) -> Result<()> {
        let mut idx = self.index.lock().unwrap();
        if idx.set_custom_tags(id, tags) {
            let _ = idx.save();
            Ok(())
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn export_catalog_json(&self) -> Result<String> {
        let cfg = self.get_config();
        let idx = self.index.lock().unwrap().clone();
        catalog_to_json(&export_catalog(&cfg, &idx))
    }

    pub fn import_catalog_json(&self, json: &str) -> Result<ImportReport> {
        let incoming = catalog_from_json(json)?;
        let mut cfg = self.config.lock().unwrap();
        let mut idx = self.index.lock().unwrap();
        let report = import_catalog(&mut cfg, &mut idx, incoming);
        cfg.save()?;
        idx.save()?;
        Ok(report)
    }

    pub fn prune_missing_now(&self) -> Result<usize> {
        let mut idx = self.index.lock().unwrap();
        let n = idx.prune_missing();
        idx.save()?;
        Ok(n)
    }

    pub fn refresh_metadata(&self) -> Result<usize> {
        if !self.config.lock().unwrap().github_metadata {
            return Err(Error::new(
                "enable Fetch GitHub metadata in Settings first",
            ));
        }
        let tools = self.index.lock().unwrap().tools.clone();
        let mut cache = GithubCache::load();
        let mut n = 0usize;
        for t in tools {
            let (Some(owner), Some(repo)) = (t.github_owner.clone(), t.github_repo.clone()) else {
                continue;
            };
            match refresh_repo(&owner, &repo, &mut cache) {
                Ok(entry) => {
                    let mut idx = self.index.lock().unwrap();
                    if let Some(tool) = idx.tools.iter_mut().find(|x| x.id == t.id) {
                        apply_cached_meta(tool, &entry);
                    }
                    n += 1;
                }
                Err(e) if e.message().contains("rate limit") => {
                    let _ = cache.save();
                    let _ = self.index.lock().unwrap().save();
                    return Err(e);
                }
                Err(_) => continue,
            }
        }
        let _ = cache.save();
        let _ = self.index.lock().unwrap().save();
        Ok(n)
    }

    pub fn get_config(&self) -> AppConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn put_config(&self, incoming: AppConfig) -> Result<()> {
        let mut cfg = self.config.lock().unwrap();
        *cfg = incoming;
        cfg.save()
    }

    pub fn icon_bytes(&self, id: &str) -> Result<(Vec<u8>, &'static str)> {
        let idx = self.index.lock().unwrap();
        let tool = idx.get(id).ok_or_else(|| Error::new("unknown tool"))?;
        let path = tool
            .icon_path
            .as_ref()
            .ok_or_else(|| Error::new("no icon"))?;
        let path = PathBuf::from(path);
        let tool_path = PathBuf::from(&tool.path);
        let allowed = path.starts_with(&tool_path)
            || tool_path.parent().is_some_and(|p| path.starts_with(p));
        if !allowed {
            return Err(Error::new("icon path not allowed"));
        }
        let bytes = fs::read(&path)?;
        let ctype = if path.extension().and_then(|s| s.to_str()) == Some("svg") {
            "image/svg+xml"
        } else {
            "image/png"
        };
        Ok((bytes, ctype))
    }

    fn tool(&self, id: &str) -> Result<Tool> {
        self.index
            .lock()
            .unwrap()
            .get(id)
            .cloned()
            .ok_or_else(|| Error::new("unknown tool"))
    }
}

pub fn filter_tools(tools: &[Tool], q: &str, filter: &str) -> Vec<Tool> {
    let mut out: Vec<Tool> = tools
        .iter()
        .filter(|t| match filter {
            "favorites" => t.favorite,
            "cli" => t.launch_mode == LaunchMode::Terminal,
            "gui" => t.launch_mode == LaunchMode::Gui,
            "appimages" => t.kind == ToolKind::Appimage,
            "repos" => t.kind == ToolKind::Repo,
            "untrusted" => !t.trusted,
            "needs-update" => t.tags.iter().any(|x| x == "needs-update"),
            f if f.starts_with("tag:") => {
                let tag = f[4..].trim();
                t.custom_tags.iter().any(|x| x.eq_ignore_ascii_case(tag))
                    || t.tags.iter().any(|x| x.eq_ignore_ascii_case(tag))
            }
            _ => true,
        })
        .cloned()
        .collect();
    if !q.is_empty() {
        let ql = q.to_ascii_lowercase();
        out.retain(|t| {
            fuzzy_match(&t.name, &ql)
                || fuzzy_match(&t.path, &ql)
                || fuzzy_match(t.runtime.as_str(), &ql)
                || t.github_key().is_some_and(|k| fuzzy_match(&k, &ql))
                || t.tags.iter().any(|tag| fuzzy_match(tag, &ql))
        });
    }
    out
}

pub fn fuzzy_match(hay: &str, needle: &str) -> bool {
    let h = hay.to_ascii_lowercase();
    if h.contains(needle) {
        return true;
    }
    let mut it = h.chars();
    for c in needle.chars() {
        loop {
            match it.next() {
                Some(x) if x == c => break,
                Some(_) => {}
                None => return false,
            }
        }
    }
    true
}

fn apply_cached_meta(tool: &mut Tool, entry: &CachedRepo) {
    if let Some(d) = &entry.description {
        if !d.is_empty() {
            tool.description = Some(d.clone());
        }
    }
    if tool.remote_url.is_none() {
        tool.remote_url = entry.html_url.clone();
    }
    tool.github_stars = entry.stars;
    tool.github_release = entry.latest_release.clone();
}

fn enrich_github(tools: &mut [Tool], force: bool) {
    let mut cache = GithubCache::load();
    let mut dirty = false;
    for tool in tools.iter_mut() {
        let (Some(owner), Some(repo)) = (tool.github_owner.clone(), tool.github_repo.clone()) else {
            continue;
        };
        let key = format!("{owner}/{repo}");
        if !force {
            if let Some(entry) = cache.get_fresh(&key).cloned() {
                apply_cached_meta(tool, &entry);
                continue;
            }
        }
        match refresh_repo(owner, repo, &mut cache) {
            Ok(entry) => {
                apply_cached_meta(tool, &entry);
                dirty = true;
            }
            Err(e) if e.message().contains("rate limit") => break,
            Err(_) => continue,
        }
    }
    if dirty {
        let _ = cache.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_subsequence() {
        assert!(fuzzy_match("GitDock", "gd"));
        assert!(fuzzy_match("hello", "hello"));
        assert!(!fuzzy_match("abc", "z"));
    }

    #[test]
    fn scan_status_includes_roots_and_error() {
        let s = ScanStatus {
            status: "error".into(),
            message: "failed".into(),
            found: 0,
            roots: vec!["/home/me/Projects".into()],
            error: Some("disk full".into()),
        };
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["roots"][0], "/home/me/Projects");
        assert_eq!(v["error"], "disk full");
    }

    #[test]
    fn tag_filter_is_case_insensitive() {
        let t = Tool {
            id: "b".into(),
            name: "beta".into(),
            custom_tags: vec!["Lab".into()],
            ..Tool::default()
        };
        assert_eq!(filter_tools(std::slice::from_ref(&t), "", "tag:lab").len(), 1);
    }

    #[test]
    fn filter_by_custom_tag() {
        let t = Tool {
            id: "a".into(),
            name: "alpha".into(),
            custom_tags: vec!["lab".into()],
            tags: vec!["lab".into(), "rust".into()],
            ..Tool::default()
        };
        assert_eq!(filter_tools(&[t.clone()], "", "tag:lab").len(), 1);
        assert!(filter_tools(&[t.clone()], "", "tag:other").is_empty());
        assert_eq!(filter_tools(&[t], "lab", "all").len(), 1);
    }

    #[test]
    fn scan_status_legacy_json_fills_defaults() {
        let s: ScanStatus =
            serde_json::from_str(r#"{"status":"idle","message":"Ready","found":0}"#).unwrap();
        assert!(s.roots.is_empty());
        assert!(s.error.is_none());
    }
}
