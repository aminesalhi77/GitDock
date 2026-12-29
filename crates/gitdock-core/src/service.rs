use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::desktop::create_desktop_icon;
use crate::error::{Error, Result};
use crate::github::fetch_repo_meta;
use crate::index::ToolIndex;
use crate::launch::{launch, open_folder, open_readme_or_github, open_url};
use crate::scan::{scan, ScanOptions};
use crate::tool::{LaunchMode, Tool, ToolKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatus {
    pub status: String,
    pub message: String,
    pub found: usize,
}

impl Default for ScanStatus {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            message: "Ready".into(),
            found: 0,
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
        Self {
            config: Mutex::new(AppConfig::load().unwrap_or_default()),
            index: Mutex::new(ToolIndex::load().unwrap_or_default()),
            scan: Mutex::new(ScanStatus::default()),
            scanning: Mutex::new(false),
        }
    }

    pub fn status(&self) -> ScanStatus {
        self.scan.lock().unwrap().clone()
    }

    pub fn list_tools(&self, q: &str, filter: &str) -> Vec<Tool> {
        let idx = self.index.lock().unwrap();
        filter_tools(&idx.tools, q, filter)
    }

    pub fn start_scan(self: &Arc<Self>) {
        let st = Arc::clone(self);
        thread::spawn(move || st.scan_blocking());
    }

    pub fn scan_blocking(&self) {
        {
            let mut flag = self.scanning.lock().unwrap();
            if *flag {
                return;
            }
            *flag = true;
        }
        {
            let mut s = self.scan.lock().unwrap();
            s.status = "scanning".into();
            s.message = "Scanning…".into();
        }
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
            enrich_github(&mut tools);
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
                *self.scanning.lock().unwrap() = false;
                return;
            }
        }
        {
            let mut s = self.scan.lock().unwrap();
            s.status = "done".into();
            s.message = format!("Found {found} tools");
            s.found = found;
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
            _ => true,
        })
        .cloned()
        .collect();
    if !q.is_empty() {
        let ql = q.to_ascii_lowercase();
        out.retain(|t| {
            fuzzy_match(&t.name, &ql)
                || fuzzy_match(&t.path, &ql)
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

fn enrich_github(tools: &mut [Tool]) {
    for tool in tools.iter_mut() {
        let (Some(owner), Some(repo)) = (&tool.github_owner, &tool.github_repo) else {
            continue;
        };
        if tool.description.is_some() {
            continue;
        }
        if let Ok(meta) = fetch_repo_meta(owner, repo) {
            if tool.description.is_none() {
                tool.description = meta.description;
            }
            if tool.remote_url.is_none() {
                tool.remote_url = meta.html_url;
            }
        }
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
}
