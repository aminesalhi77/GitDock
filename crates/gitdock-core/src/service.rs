use std::any::Any;
use std::collections::HashMap;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};

use crate::config::{normalize_accent, normalize_skin, AppConfig};
use crate::desktop::create_desktop_icon;
use crate::discover::{
    clone_github_repo, date_days_ago, list_release_assets, search_repos, tool_from_download,
    trending_repos, DiscoverRelease, DiscoverRepo, DownloadProgress, RepoWatchers,
};
use crate::scan::{scan, ScanOptions};
use crate::error::{Error, Result};
use crate::github::{fetch_avatar, fetch_repo_meta};
use crate::index::ToolIndex;
use crate::store::{ScanRecord, Store};
use crate::time::now_iso8601;
use crate::launch::{
    launch, open_folder, open_in_editor, open_readme_or_github, open_url, repo_has_remote_updates,
};
use crate::time::now_unix;
use crate::tool::{mark_duplicates, LaunchMode, Tool, ToolKind};

/// Resets the download-busy flag when dropped (normal exit or panic).
struct BusyReset<'a>(&'a Mutex<bool>);

impl Drop for BusyReset<'_> {
    fn drop(&mut self) {
        if let Ok(mut busy) = self.0.lock() {
            *busy = false;
        }
    }
}

const DISCOVER_CACHE_SECS: u64 = 180;
const AVATAR_CACHE_SECS: u64 = 3600;
// Trending changes slowly; keep it a little longer than search so a visit to Discover
// does not spend GitHub's unauthenticated quota again.
const TRENDING_CACHE_SECS: u64 = 900;
const TRENDING_DAYS: u64 = 30;
const WATCHERS_CACHE_SECS: u64 = 3600;
// One watcher lookup is one GitHub request, so cap how many a single call may make.
const MAX_WATCHER_LOOKUPS: usize = 24;
const WATCHER_THREADS: usize = 6;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStatus {
    pub status: String,
    pub message: String,
    pub found: usize,
    #[serde(default)]
    pub roots: Vec<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub current_root: String,
    #[serde(default)]
    pub dirs_visited: u64,
    #[serde(default)]
    pub repos_found: u64,
    #[serde(default)]
    pub skipped_dirs: u64,
    /// `idle` | `discover` | `catalog` | `done` | `error`
    #[serde(default)]
    pub phase: String,
    /// Last scan panic or save error. Cleared after a successful scan.
    #[serde(default)]
    pub last_error: Option<String>,
}

impl Default for ScanStatus {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            message: "Ready".into(),
            found: 0,
            roots: Vec::new(),
            error: None,
            current_root: String::new(),
            dirs_visited: 0,
            repos_found: 0,
            skipped_dirs: 0,
            phase: "idle".into(),
            last_error: None,
        }
    }
}

/// Cached avatar bytes plus their content type.
type AvatarCache = Mutex<HashMap<String, CacheEntry<(Vec<u8>, &'static str)>>>;

struct CacheEntry<T> {
    at: u64,
    value: T,
}

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub index: Mutex<ToolIndex>,
    store: Mutex<Store>,
    scan: Mutex<ScanStatus>,
    scanning: Mutex<bool>,
    search_cache: Mutex<HashMap<String, CacheEntry<Vec<DiscoverRepo>>>>,
    watchers_cache: Mutex<HashMap<String, CacheEntry<u64>>>,
    release_cache: Mutex<HashMap<String, CacheEntry<DiscoverRelease>>>,
    avatar_cache: AvatarCache,
    download: Mutex<DownloadProgress>,
    download_busy: Mutex<bool>,
    download_cancel: Mutex<Arc<AtomicBool>>,
    scan_progress: Arc<Mutex<crate::scan::ScanProgress>>,
    scan_cancel: Arc<AtomicBool>,
}

impl AppState {
    pub fn load() -> Self {
        let config = AppConfig::load().unwrap_or_default();
        let mut store = match Store::open(&crate::paths::db_path()) {
            Ok(s) => s,
            Err(_) => Store::open_in_memory().expect("in-memory sqlite"),
        };
        let index = match store.load_index() {
            Ok(idx) if !idx.tools.is_empty() => idx,
            Ok(_) | Err(_) => {
                let json = crate::paths::index_path();
                if json.exists() {
                    ToolIndex::load_from(&json).unwrap_or_default()
                } else {
                    ToolIndex::default()
                }
            }
        };
        if !index.tools.is_empty() {
            let _ = store.replace_index(&index);
        }
        let found = index.tools.len();
        let roots: Vec<String> = config
            .scan_roots_or_default()
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let scan = if found > 0 {
            ScanStatus {
                status: "done".into(),
                phase: "done".into(),
                message: format!("Found {found} tools"),
                found,
                roots,
                error: None,
                ..ScanStatus::default()
            }
        } else {
            ScanStatus {
                status: "idle".into(),
                phase: "idle".into(),
                message: "Ready".into(),
                found: 0,
                roots,
                error: None,
                ..ScanStatus::default()
            }
        };
        Self {
            config: Mutex::new(config),
            index: Mutex::new(index),
            store: Mutex::new(store),
            scan: Mutex::new(scan),
            scanning: Mutex::new(false),
            search_cache: Mutex::new(HashMap::new()),
            watchers_cache: Mutex::new(HashMap::new()),
            release_cache: Mutex::new(HashMap::new()),
            avatar_cache: Mutex::new(HashMap::new()),
            download: Mutex::new(DownloadProgress::default()),
            download_busy: Mutex::new(false),
            download_cancel: Mutex::new(Arc::new(AtomicBool::new(false))),
            scan_progress: Arc::new(Mutex::new(crate::scan::ScanProgress::default())),
            scan_cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    fn persist(&self, idx: &ToolIndex) -> Result<()> {
        self.store.lock().unwrap().replace_index(idx)
    }

    fn github_token(&self) -> Option<String> {
        let t = self.config.lock().unwrap().github_token.trim().to_string();
        if t.is_empty() {
            None
        } else {
            Some(t)
        }
    }

    pub fn status(&self) -> ScanStatus {
        let mut s = self.scan.lock().unwrap().clone();
        if s.roots.is_empty() {
            s.roots = self.effective_roots();
        }
        if let Ok(p) = self.scan_progress.lock() {
            s.current_root = p.current_root.clone();
            s.dirs_visited = p.dirs_visited;
            s.repos_found = p.repos_found;
            s.skipped_dirs = p.skipped_dirs;
        }
        s
    }

    pub fn list_tools(&self, q: &str, filter: &str) -> Vec<Tool> {
        let (github_only, include_local_apps, include_other_git) = {
            let cfg = self.config.lock().unwrap();
            (cfg.github_only, cfg.include_local_apps, cfg.include_other_git)
        };
        let idx = self.index.lock().unwrap();
        let mut tools = idx.tools.clone();
        mark_duplicates(&mut tools);
        let mut tools = filter_tools(
            &tools,
            q,
            filter,
            github_only,
            include_local_apps,
            include_other_git,
        );
        if !q.trim().is_empty() {
            crate::rank::rank_tools(q, &mut tools);
        }
        tools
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
        s.phase = "discover".into();
        s.message = "Discovering…".into();
        s.error = None;
        s.roots = roots;
        self.scan_cancel.store(false, Ordering::Relaxed);
        if let Ok(mut p) = self.scan_progress.lock() {
            *p = crate::scan::ScanProgress::default();
        }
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
        let result = panic::catch_unwind(AssertUnwindSafe(|| self.run_scan_inner()));
        {
            let mut scanning = self.scanning.lock().unwrap_or_else(|e| e.into_inner());
            *scanning = false;
        }
        if let Err(payload) = result {
            let msg = panic_message(payload.as_ref());
            let mut s = self.scan.lock().unwrap_or_else(|e| e.into_inner());
            s.status = "error".into();
            s.phase = "error".into();
            s.message = "Scan aborted".into();
            s.error = Some(msg.clone());
            s.last_error = Some(msg);
        }
    }

    fn run_scan_inner(&self) {
        let (roots, include, github_meta, github_only, include_other_git, include_local_apps) = {
            let cfg = self.config.lock().unwrap();
            (
                cfg.scan_roots_or_default(),
                cfg.include_unknown_executables,
                cfg.github_metadata,
                cfg.github_only,
                cfg.include_other_git,
                cfg.include_local_apps,
            )
        };
        {
            let mut s = self.scan.lock().unwrap();
            s.status = "scanning".into();
            s.phase = "discover".into();
            s.message = "Discovering…".into();
        }
        let opts = ScanOptions {
            roots,
            include_unknown_executables: include,
            github_only,
            include_other_git,
            include_local_apps,
            progress: Some(Arc::clone(&self.scan_progress)),
            cancel: Some(Arc::clone(&self.scan_cancel)),
            ..ScanOptions::default()
        };
        let mut tools = scan(&opts);
        {
            let mut s = self.scan.lock().unwrap();
            s.phase = "catalog".into();
            s.message = "Saving catalog…".into();
            s.found = tools.len();
        }
        if github_meta {
            enrich_github(&mut tools);
        }
        let found = tools.len();
        let started = now_iso8601();
        let save_err = {
            let mut idx = self.index.lock().unwrap();
            idx.upsert_scanned(tools);
            idx.prune_missing();
            self.persist(&idx).err()
        };
        let rec = ScanRecord {
            id: 0,
            started_at: started,
            finished_at: Some(now_iso8601()),
            found: found as i64,
            roots_json: serde_json::to_string(&self.effective_roots()).unwrap_or_else(|_| "[]".into()),
            error: save_err.as_ref().map(|e| e.to_string()),
        };
        let hist_err = self.store.lock().unwrap().record_scan(&rec).err();
        if let Some(e) = save_err.or(hist_err) {
            let mut s = self.scan.lock().unwrap();
            s.status = "error".into();
            s.phase = "error".into();
            s.message = format!("scan save failed: {e}");
            s.error = Some(e.to_string());
            s.last_error = Some(e.to_string());
            return;
        }
        {
            let mut s = self.scan.lock().unwrap();
            s.status = "done".into();
            s.phase = "done".into();
            s.last_error = None;
            s.message = if found == 0 && github_only {
                "No GitHub tools found. Open Settings or click Local.".into()
            } else {
                format!("Found {found} tools")
            };
            s.found = found;
            s.error = None;
        }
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
            self.persist(&idx)?;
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
            self.persist(&idx)?;
            Ok(next)
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn set_trusted(&self, id: &str, trusted: bool) -> Result<bool> {
        let mut idx = self.index.lock().unwrap();
        if idx.set_trusted(id, trusted) {
            self.persist(&idx)?;
            Ok(trusted)
        } else {
            Err(Error::new("unknown tool"))
        }
    }

    pub fn forget(&self, id: &str) -> Result<()> {
        let mut idx = self.index.lock().unwrap();
        if idx.forget(id) {
            self.persist(&idx)?;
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

    pub fn open_github_page(&self, owner: &str, repo: &str, page: &str) -> Result<()> {
        let url = crate::git::github_page_url(owner, repo, page)
            .ok_or_else(|| Error::new("invalid GitHub owner/repo"))?;
        open_url(&url)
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
            self.persist(&idx)?;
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
            let has_update = repo_has_remote_updates(&repo);
            let mut idx = self.index.lock().unwrap();
            let mut tags = idx.get(&t.id).map(|x| x.tags.clone()).unwrap_or_default();
            if apply_needs_update_tag(&mut tags, has_update) && idx.set_tags(&t.id, tags) && has_update
            {
                marked += 1;
            }
        }
        {
            let idx = self.index.lock().unwrap();
            self.persist(&idx)?;
        }
        Ok(marked)
    }

    pub fn get_config(&self) -> AppConfig {
        self.config.lock().unwrap().clone()
    }

    pub fn put_config(&self, incoming: AppConfig) -> Result<()> {
        let mut cfg = self.config.lock().unwrap();
        let mut next = incoming;
        next.accent = normalize_accent(&next.accent);
        next.skin = normalize_skin(&next.skin);
        *cfg = next;
        cfg.save()
    }

    pub fn discover_search(&self, q: &str, category: &str) -> Result<Vec<DiscoverRepo>> {
        let cat = match category {
            "cli" | "appimages" | "utilities" => category,
            _ => "all",
        };
        let key = format!("{cat}\0{}", q.trim().to_ascii_lowercase());
        {
            let cache = self.search_cache.lock().unwrap();
            if let Some(hit) = cache.get(&key) {
                if now_unix().saturating_sub(hit.at) < DISCOVER_CACHE_SECS {
                    return Ok(hit.value.clone());
                }
            }
        }
        let token = self.github_token();
        // Search itself is one GitHub request. Do not fan out to /releases/latest
        // per hit — that hung Discover and burned the rate limit before results.
        let repos = search_repos(q, cat, token.as_deref())?;
        self.search_cache.lock().unwrap().insert(
            key,
            CacheEntry {
                at: now_unix(),
                value: repos.clone(),
            },
        );
        Ok(repos)
    }

    /// Trending repos for a category chip: the most-starred repos created in the last
    /// `TRENDING_DAYS` days. Shown on Discover before the first search.
    pub fn discover_trending(&self, category: &str) -> Result<Vec<DiscoverRepo>> {
        let cat = match category {
            "cli" | "appimages" | "utilities" => category,
            _ => "all",
        };
        let key = format!("trending\0{cat}");
        {
            let cache = self.search_cache.lock().unwrap();
            if let Some(hit) = cache.get(&key) {
                if now_unix().saturating_sub(hit.at) < TRENDING_CACHE_SECS {
                    return Ok(hit.value.clone());
                }
            }
        }
        let token = self.github_token();
        let since = date_days_ago(now_unix(), TRENDING_DAYS);
        let repos = trending_repos(cat, token.as_deref(), &since)?;
        self.search_cache.lock().unwrap().insert(
            key,
            CacheEntry {
                at: now_unix(),
                value: repos.clone(),
            },
        );
        Ok(repos)
    }

    /// Watcher counts for "owner/repo" names, fetched concurrently and cached per repo.
    /// A repo whose count cannot be read is left out, so one failed lookup never hides
    /// the rest of the grid.
    pub fn discover_watchers(&self, names: &[String]) -> Vec<RepoWatchers> {
        let now = now_unix();
        let mut out = Vec::new();
        let mut todo: Vec<(String, String)> = Vec::new();
        for raw in names.iter().take(MAX_WATCHER_LOOKUPS) {
            let Some((owner, repo)) = raw.split_once('/') else {
                continue;
            };
            if !crate::git::valid_github_component(owner) || !crate::git::valid_github_component(repo) {
                continue;
            }
            let key = format!("{}/{}", owner.to_ascii_lowercase(), repo.to_ascii_lowercase());
            let cached = {
                let cache = self.watchers_cache.lock().unwrap();
                cache
                    .get(&key)
                    .filter(|hit| now.saturating_sub(hit.at) < WATCHERS_CACHE_SECS)
                    .map(|hit| hit.value)
            };
            match cached {
                Some(watchers) => out.push(RepoWatchers {
                    owner: owner.to_string(),
                    repo: repo.to_string(),
                    watchers,
                }),
                None => todo.push((owner.to_string(), repo.to_string())),
            }
        }
        let token = self.github_token();
        for chunk in todo.chunks(WATCHER_THREADS) {
            let found: Vec<(String, String, u64)> = thread::scope(|scope| {
                let handles: Vec<_> = chunk
                    .iter()
                    .map(|(owner, repo)| {
                        let token = token.as_deref();
                        scope.spawn(move || {
                            crate::discover::repo_watchers(owner, repo, token)
                                .ok()
                                .map(|w| (owner.clone(), repo.clone(), w))
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .filter_map(|h| h.join().ok().flatten())
                    .collect()
            });
            let mut cache = self.watchers_cache.lock().unwrap();
            for (owner, repo, watchers) in found {
                let key = format!("{}/{}", owner.to_ascii_lowercase(), repo.to_ascii_lowercase());
                cache.insert(key, CacheEntry { at: now, value: watchers });
                out.push(RepoWatchers {
                    owner,
                    repo,
                    watchers,
                });
            }
        }
        out
    }

    pub fn discover_icon(&self, owner: &str, url: &str) -> Result<(Vec<u8>, &'static str)> {
        if !crate::git::valid_github_component(owner) {
            return Err(Error::new("invalid owner"));
        }
        let key = owner.to_ascii_lowercase();
        {
            let cache = self.avatar_cache.lock().unwrap();
            if let Some(hit) = cache.get(&key) {
                if now_unix().saturating_sub(hit.at) < AVATAR_CACHE_SECS {
                    return Ok(hit.value.clone());
                }
            }
        }
        let got = fetch_avatar(url)?;
        self.avatar_cache.lock().unwrap().insert(
            key,
            CacheEntry {
                at: now_unix(),
                value: got.clone(),
            },
        );
        Ok(got)
    }

    pub fn discover_assets(&self, owner: &str, repo: &str) -> Result<DiscoverRelease> {
        let key = format!("{owner}/{repo}").to_ascii_lowercase();
        {
            let cache = self.release_cache.lock().unwrap();
            if let Some(hit) = cache.get(&key) {
                if now_unix().saturating_sub(hit.at) < DISCOVER_CACHE_SECS {
                    return Ok(hit.value.clone());
                }
            }
        }
        let token = self.github_token();
        let rel = list_release_assets(owner, repo, token.as_deref())?;
        self.release_cache.lock().unwrap().insert(
            key,
            CacheEntry {
                at: now_unix(),
                value: rel.clone(),
            },
        );
        Ok(rel)
    }

    pub fn download_progress(&self) -> DownloadProgress {
        // Tolerate a poisoned lock so one earlier panic cannot break every later poll.
        self.download.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn cancel_download(&self) {
        self.download_cancel.lock().unwrap().store(true, Ordering::SeqCst);
        let mut p = self.download.lock().unwrap();
        mark_cancelled(&mut p);
    }

    pub fn start_download(
        self: &Arc<Self>,
        url: String,
        filename: String,
        owner: String,
        repo: String,
        description: Option<String>,
        extract: bool,
    ) -> Result<()> {
        let _ = (url, filename, extract);
        {
            let mut busy = self.download_busy.lock().unwrap();
            if *busy {
                return Err(Error::new("a download is already in progress"));
            }
            *busy = true;
        }
        let cancel = {
            let mut slot = self.download_cancel.lock().unwrap();
            *slot = Arc::new(AtomicBool::new(false));
            Arc::clone(&slot)
        };
        *self.download.lock().unwrap() = DownloadProgress {
            status: "queued".into(),
            bytes: 0,
            total: 0,
            message: "Starting git clone".into(),
            path: None,
            checksum: String::new(),
        };
        let dest_dir = self.config.lock().unwrap().download_dir_or_default();
        let token = self.github_token();
        let st = Arc::clone(self);
        thread::spawn(move || {
            // Clears the busy flag however this worker ends, including a panic,
            // so one failed clone can never block every later download.
            let _busy = BusyReset(&st.download_busy);
            // A panic must not leave the status stuck on "cloning" (the UI would
            // then wait minutes). Turn it into a visible error instead.
            let work = || {
                let result = clone_github_repo(
                    &owner,
                    &repo,
                    &dest_dir,
                    token.as_deref(),
                    &cancel,
                    |p| {
                        if !cancel.load(Ordering::SeqCst) {
                            *st.download.lock().unwrap() = p.clone();
                        }
                    },
                );
                match result {
                    Ok(path) => {
                        *st.download.lock().unwrap() = DownloadProgress {
                            status: "indexing".into(),
                            bytes: 0,
                            total: 0,
                            message: format!("Indexing {owner}/{repo}…"),
                            path: Some(path.to_string_lossy().into_owned()),
                            checksum: String::new(),
                        };
                        let mut tools = {
                            let opts = ScanOptions {
                                roots: vec![path.clone()],
                                github_only: true,
                                include_local_apps: false,
                                include_unknown_executables: false,
                                max_millis: 20_000,
                                ..ScanOptions::default()
                            };
                            scan(&opts)
                        };
                        if tools.is_empty() {
                            tools.push(tool_from_download(&path, &owner, &repo, description));
                        }
                        let save_err = {
                            let mut idx = st.index.lock().unwrap();
                            for mut tool in tools {
                                if !tool.tags.iter().any(|t| t == "downloaded") {
                                    tool.tags.push("downloaded".into());
                                }
                                idx.insert_tool(tool);
                            }
                            st.persist(&idx).err()
                        };
                        let mut p = st.download.lock().unwrap();
                        p.path = Some(path.to_string_lossy().into_owned());
                        if let Some(e) = save_err {
                            p.status = "error".into();
                            p.message = format!("cloned but could not update the index: {e}");
                        } else {
                            p.status = "done".into();
                            p.message = format!(
                                "Cloned to {}. Indexed; GitDock never auto-launches.",
                                path.display()
                            );
                        }
                    }
                    Err(e) => {
                        let message = crate::error::redact_secret(e.message(), token.as_deref().unwrap_or(""));
                        let mut p = st.download.lock().unwrap();
                        apply_failure(&mut p, cancel.load(Ordering::SeqCst), message);
                    }
                }
            };
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).is_err() {
                let mut p = st.download.lock().unwrap_or_else(|e| e.into_inner());
                apply_failure(
                    &mut p,
                    cancel.load(Ordering::SeqCst),
                    "The download failed unexpectedly. Please retry.".into(),
                );
            }
        });
        Ok(())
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
        if !crate::scan::icon_path_allowed(&path, &tool_path) {
            return Err(Error::new("icon path not allowed"));
        }
        const MAX_ICON: u64 = 2 * 1024 * 1024;
        let meta = fs::metadata(&path)?;
        if meta.len() > MAX_ICON {
            return Err(Error::new("icon too large"));
        }
        let bytes = fs::read(&path)?;
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let ctype = match ext.as_str() {
            "svg" => "image/svg+xml",
            "ico" => "image/x-icon",
            "jpg" | "jpeg" => "image/jpeg",
            "webp" => "image/webp",
            _ => "image/png",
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

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        format!("scan panicked: {s}")
    } else if let Some(s) = payload.downcast_ref::<String>() {
        format!("scan panicked: {s}")
    } else {
        "scan panicked; lock released".into()
    }
}

fn apply_needs_update_tag(tags: &mut Vec<String>, has_update: bool) -> bool {
    let has = tags.iter().any(|x| x == "needs-update");
    if has_update && !has {
        tags.push("needs-update".into());
        true
    } else if !has_update && has {
        tags.retain(|x| x != "needs-update");
        true
    } else {
        false
    }
}

pub fn filter_tools(
    tools: &[Tool],
    q: &str,
    filter: &str,
    github_only: bool,
    include_local_apps: bool,
    include_other_git: bool,
) -> Vec<Tool> {
    let mut out: Vec<Tool> = tools
        .iter()
        .filter(|t| {
            if github_only && !t.has_github_provenance() {
                let local_app = include_local_apps
                    && (t.kind == ToolKind::Appimage
                        || t.kind == ToolKind::DesktopEntry
                        || t.tags.iter().any(|x| x == "app"));
                let other_git = include_other_git && t.kind == ToolKind::Repo;
                if !local_app && !other_git {
                    return false;
                }
            }
            match filter {
                "favorites" => t.favorite,
                "cli" => t.role == "cli" || (t.role.is_empty() && t.launch_mode == LaunchMode::Terminal),
                "gui" => {
                    t.role == "gui"
                        || t.role == "game"
                        || (t.role.is_empty()
                            && t.launch_mode == LaunchMode::Gui
                            && t.intent != crate::tool::RunIntent::DocsOnly)
                }
                "appimages" => t.kind == ToolKind::Appimage,
                "repos" => t.kind == ToolKind::Repo,
                "untrusted" => !t.trusted,
                "needs-update" => t.tags.iter().any(|x| x == "needs-update"),
                "ready" => {
                    t.plan_status == "ready"
                        || (t.plan_status.is_empty() && !t.launch_command.trim().is_empty())
                }
                "needs-setup" => t.plan_status == "missing-runtime",
                "docs" => {
                    t.role == "docs"
                        || t.intent == crate::tool::RunIntent::DocsOnly
                        || t.tags.iter().any(|x| x == "docs-only")
                }
                _ => true,
            }
        })
        .cloned()
        .collect();
    if !q.is_empty() {
        let ql = q.to_ascii_lowercase();
        out.retain(|t| {
            fuzzy_match(&t.name, &ql)
                || fuzzy_match(&t.path, &ql)
                || fuzzy_match(t.runtime.as_str(), &ql)
                || fuzzy_match(&t.role, &ql)
                || t.github_key().is_some_and(|k| fuzzy_match(&k, &ql))
                || t.github_owner.as_deref().is_some_and(|s| fuzzy_match(s, &ql))
                || t.github_repo.as_deref().is_some_and(|s| fuzzy_match(s, &ql))
                || t.description.as_deref().is_some_and(|s| fuzzy_match(s, &ql))
                || t.caveat.as_deref().is_some_and(|s| fuzzy_match(s, &ql))
                || t.framework.as_deref().is_some_and(|s| fuzzy_match(s, &ql))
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

/// Show a cancel in the progress state while a download is still running.
/// Covers `queued` too, so a cancel before git prints anything still reads `cancelled`.
fn mark_cancelled(p: &mut DownloadProgress) {
    if matches!(
        p.status.as_str(),
        "queued" | "downloading" | "verifying" | "extracting" | "cloning"
    ) {
        p.status = "cancelled".into();
        p.message = "Download cancelled".into();
    }
}

/// Final status for a download worker that ends in failure. A user cancel always
/// wins: a late error, or a panic after cancel, must not replace `cancelled`.
fn apply_failure(p: &mut DownloadProgress, cancelled: bool, message: String) {
    if cancelled || p.status == "cancelled" {
        p.status = "cancelled".into();
        p.message = "Download cancelled".into();
    } else {
        p.status = "error".into();
        p.message = message;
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

    fn progress_with(status: &str) -> DownloadProgress {
        DownloadProgress {
            status: status.into(),
            ..DownloadProgress::default()
        }
    }

    #[test]
    fn a_failure_after_cancel_stays_cancelled() {
        let mut p = progress_with("cloning");
        apply_failure(&mut p, true, "fatal: the remote end hung up".into());
        assert_eq!(p.status, "cancelled");
        assert_eq!(p.message, "Download cancelled");
    }

    #[test]
    fn a_late_error_cannot_replace_a_cancel() {
        let mut p = progress_with("cancelled");
        apply_failure(&mut p, false, "fatal: late git error".into());
        assert_eq!(p.status, "cancelled");
    }

    #[test]
    fn a_real_failure_still_reports_error() {
        let mut p = progress_with("cloning");
        apply_failure(&mut p, false, "repository not found".into());
        assert_eq!(p.status, "error");
        assert_eq!(p.message, "repository not found");
    }

    #[test]
    fn cancel_marks_queued_and_running_downloads_only() {
        let mut queued = progress_with("queued");
        mark_cancelled(&mut queued);
        assert_eq!(queued.status, "cancelled");

        let mut indexing = progress_with("indexing");
        mark_cancelled(&mut indexing);
        assert_eq!(indexing.status, "indexing");
    }

    #[test]
    fn scan_status_includes_roots_and_error() {
        let s = ScanStatus {
            status: "error".into(),
            message: "failed".into(),
            found: 0,
            roots: vec!["/home/me/Projects".into()],
            error: Some("disk full".into()),
            ..ScanStatus::default()
        };
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["roots"][0], "/home/me/Projects");
        assert_eq!(v["error"], "disk full");
    }

    #[test]
    fn scan_status_legacy_json_fills_defaults() {
        let s: ScanStatus =
            serde_json::from_str(r#"{"status":"idle","message":"Ready","found":0}"#).unwrap();
        assert!(s.roots.is_empty());
        assert!(s.error.is_none());
    }

    fn sample(id: &str, github: bool) -> Tool {
        Tool {
            id: id.into(),
            name: id.into(),
            path: format!("/tmp/{id}"),
            github_owner: if github { Some("acme".into()) } else { None },
            github_repo: if github { Some(id.into()) } else { None },
            tags: if github {
                vec!["github".into()]
            } else {
                vec![]
            },
            ..Tool::default()
        }
    }

    #[test]
    fn github_only_hides_local_without_provenance() {
        let tools = vec![
            sample("repo", true),
            sample("localbin", false),
            Tool {
                id: "dl".into(),
                name: "dl".into(),
                path: "/tmp/dl".into(),
                tags: vec!["downloaded".into()],
                ..Tool::default()
            },
        ];
        let shown = filter_tools(&tools, "", "all", true, false, false);
        let ids: Vec<_> = shown.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, vec!["repo", "dl"]);
        let all = filter_tools(&tools, "", "all", false, false, false);
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn search_matches_description_and_caveat() {
        let tools = vec![Tool {
            id: "n".into(),
            name: "nuclei".into(),
            path: "/tmp/nuclei".into(),
            github_owner: Some("projectdiscovery".into()),
            github_repo: Some("nuclei".into()),
            description: Some("Go CLI project · cmd/nuclei".into()),
            caveat: Some("Go project — install Go to run".into()),
            role: "cli".into(),
            plan_status: "missing-runtime".into(),
            tags: vec!["github".into()],
            ..Tool::default()
        }];
        let hit = filter_tools(&tools, "cmd/nuclei", "all", false, false, false);
        assert_eq!(hit.len(), 1);
        let hit = filter_tools(&tools, "install Go", "all", false, false, false);
        assert_eq!(hit.len(), 1);
        let ready = filter_tools(&tools, "", "ready", false, false, false);
        assert!(ready.is_empty());
        let setup = filter_tools(&tools, "", "needs-setup", false, false, false);
        assert_eq!(setup.len(), 1);
        let cli = filter_tools(&tools, "", "cli", false, false, false);
        assert_eq!(cli.len(), 1);
    }

    #[test]
    fn needs_update_tag_clears_when_current() {
        let mut tags = vec!["github".into(), "needs-update".into()];
        assert!(apply_needs_update_tag(&mut tags, false));
        assert!(!tags.iter().any(|t| t == "needs-update"));
        assert!(apply_needs_update_tag(&mut tags, true));
        assert!(tags.iter().any(|t| t == "needs-update"));
        assert!(!apply_needs_update_tag(&mut tags, true));
    }

    #[test]
    fn scan_panic_releases_scanning_flag() {
        let scanning = Mutex::new(true);
        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            panic!("boom");
        }));
        assert!(result.is_err());
        {
            let mut guard = scanning.lock().unwrap_or_else(|e| e.into_inner());
            *guard = false;
        }
        assert!(!*scanning.lock().unwrap_or_else(|e| e.into_inner()));
    }

    #[test]
    fn panic_message_is_surfaced_as_last_error() {
        let payload: Box<dyn Any + Send> = Box::new("boom");
        let msg = panic_message(payload.as_ref());
        assert_eq!(msg, "scan panicked: boom");
        let s = ScanStatus {
            last_error: Some(msg),
            ..Default::default()
        };
        assert_eq!(s.last_error.as_deref(), Some("scan panicked: boom"));
    }
}
