use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::git::{find_github_in_text, parse_github_remote, read_origin_from_git_dir};
use crate::hash::stable_id;
use crate::paths::default_scan_roots;
use crate::time::now_iso8601;
use crate::tool::{
    detect_runtime, mark_duplicates, LaunchMode, Tool, ToolKind, CONFIDENCE_HIGH_APPIMAGE,
    CONFIDENCE_HIGH_DESKTOP, CONFIDENCE_HIGH_GIT, CONFIDENCE_HIGH_RELEASE, CONFIDENCE_LOW,
    CONFIDENCE_MED_BUILD, CONFIDENCE_MED_MANIFEST, CONFIDENCE_MED_SCRIPT,
};

pub const MAX_METADATA_BYTES: u64 = 50 * 1024 * 1024;
const MAX_DEPTH: u32 = 8;
const MAX_ENTRIES: u64 = 100_000;
const SYMLINK_DEPTH_LIMIT: u32 = 1;

const EXCLUDE_DIR_NAMES: &[&str] = &[
    "node_modules",
    "target",
    ".venv",
    "venv",
    "__pycache__",
    ".cache",
    ".git",
    "vendor",
    "Pictures",
    "Videos",
    "Music",
    "Movies",
    "Public",
    "Templates",
    "Steam",
    "steamapps",
    "snap",
];

const PROJECTISH_DIR_NAMES: &[&str] = &[
    "projects",
    "project",
    "src",
    "source",
    "code",
    "dev",
    "git",
    "github",
    "repos",
    "repo",
    "workspace",
    "work",
    "developer",
    "applications",
    "downloads",
    "desktop",
    "bin",
    "opt",
    "tools",
    "go",
    "sites",
    "gitdock",
    "studio",
    "www",
    "coding",
    "programming",
    "forks",
    "clones",
    "lab",
    "labs",
];

const CONTAINER_DIR_NAMES: &[&str] = &[
    "documents",
    "docs",
    "onedrive",
    "dropbox",
    "google drive",
    "icloud drive",
];

fn name_eq_any(name: &str, names: &[&str]) -> bool {
    names.iter().any(|n| n.eq_ignore_ascii_case(name))
}

fn is_projectish_name(name: &str) -> bool {
    name_eq_any(name, PROJECTISH_DIR_NAMES)
}

fn is_container_name(name: &str) -> bool {
    name_eq_any(name, CONTAINER_DIR_NAMES)
}

fn is_home_path(path: &Path, home: Option<&Path>) -> bool {
    home.is_some_and(|h| h == path)
}

fn inside_allowed(path: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|a| path == a || path.starts_with(a))
}

fn toward_allowed(path: &Path, allowed: &[PathBuf]) -> bool {
    allowed.iter().any(|a| a.starts_with(path))
}

fn is_gated_dir(path: &Path, root: &Path) -> bool {
    if path == root {
        return false;
    }
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    name.starts_with('.') || matches!(name, "AppData" | "Library" | "Application Data")
}

fn dir_has_project_signal(path: &Path) -> bool {
    path.join(".git").exists()
        || path.join("Cargo.toml").is_file()
        || path.join("package.json").is_file()
        || path.join("go.mod").is_file()
        || path.join("pyproject.toml").is_file()
        || path.join(".github").is_dir()
        || path.join("README.md").is_file()
        || path.join("readme.md").is_file()
}

fn immediate_child_has_project_signal(path: &Path) -> bool {
    let Ok(rd) = fs::read_dir(path) else {
        return false;
    };
    rd.flatten().any(|ent| {
        let child = ent.path();
        if !child.is_dir() {
            return false;
        }
        let fname = ent.file_name();
        let name = fname.to_string_lossy();
        if name_eq_any(name.as_ref(), EXCLUDE_DIR_NAMES) || name.starts_with('.') {
            return false;
        }
        dir_has_project_signal(&child)
    })
}

/// Whether to recurse into `child` while walking `parent`.
fn should_descend(
    parent: &Path,
    child: &Path,
    root: &Path,
    allowed: &[PathBuf],
    home: Option<&Path>,
) -> bool {
    if inside_allowed(child, allowed) || toward_allowed(child, allowed) {
        return true;
    }
    if is_gated_dir(child, root) && !inside_allowed(child, allowed) && !toward_allowed(child, allowed)
    {
        return false;
    }
    if is_gated_dir(parent, root) && !inside_allowed(parent, allowed) {
        return false;
    }
    let name = child.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if name_eq_any(name, EXCLUDE_DIR_NAMES) {
        return false;
    }
    let parent_name = parent.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let from_home = parent == root && is_home_path(parent, home);
    let selective = from_home || is_container_name(parent_name);
    if !selective {
        return true;
    }
    is_projectish_name(name)
        || is_container_name(name)
        || dir_has_project_signal(child)
        || (from_home && immediate_child_has_project_signal(child))
}

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub roots: Vec<PathBuf>,
    pub include_unknown_executables: bool,
    /// When true (default), only GitHub-provenance tools are indexed.
    pub github_only: bool,
    /// Index git checkouts whose origin is not github.com.
    pub include_other_git: bool,
    /// Index AppImages / desktop / .app even without GitHub metadata.
    pub include_local_apps: bool,
    pub max_file_bytes: u64,
    pub max_symlink_depth: u32,
    pub max_depth: u32,
    pub max_entries: u64,
    /// Hidden directories we still enter (e.g. ~/.local/bin).
    pub allowed_hidden: Vec<PathBuf>,
    /// Override `$HOME` for selective first-level walking (tests and unusual layouts).
    pub home: Option<PathBuf>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            roots: default_scan_roots(),
            include_unknown_executables: false,
            github_only: true,
            include_other_git: false,
            include_local_apps: false,
            max_file_bytes: MAX_METADATA_BYTES,
            max_symlink_depth: SYMLINK_DEPTH_LIMIT,
            max_depth: MAX_DEPTH,
            max_entries: MAX_ENTRIES,
            allowed_hidden: Vec::new(),
            home: None,
        }
    }
}

impl ScanOptions {
    fn index_local_apps(&self) -> bool {
        !self.github_only || self.include_local_apps
    }
}

#[derive(Default)]
struct DirInfo {
    has_git: bool,
    git_origin: Option<String>,
    github_from_text: Vec<(String, String)>,
    description: Option<String>,
    icon_path: Option<PathBuf>,
    has_makefile: bool,
    has_manifest: bool,
    peek_binaries: Vec<PathBuf>,
    scripts: Vec<PathBuf>,
    binaries: Vec<PathBuf>,
    appimages: Vec<PathBuf>,
    desktops: Vec<PathBuf>,
    app_bundles: Vec<PathBuf>,
    has_readme: bool,
}

pub fn scan(opts: &ScanOptions) -> Vec<Tool> {
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let mut dirs: HashMap<PathBuf, DirInfo> = HashMap::new();
    let mut entries: u64 = 0;
    let last_seen = now_iso8601();

    let mut allowed = crate::platform::hidden_scan_roots();
    allowed.extend(opts.allowed_hidden.iter().cloned());
    for root in &opts.roots {
        allowed.push(root.join(".local").join("bin"));
        allowed.push(root.join(".local").join("share").join("applications"));
        allowed.extend(root.ancestors().filter_map(|anc| {
            let name = anc.file_name()?.to_str()?;
            if name.starts_with('.') {
                Some(anc.to_path_buf())
            } else {
                None
            }
        }));
    }

    let home = opts.home.clone().or_else(crate::paths::home_dir);
    let mut roots = opts.roots.clone();
    roots.sort_by_key(|r| u8::from(is_home_path(r.as_path(), home.as_deref())));

    for root in &roots {
        if !root.exists() {
            continue;
        }
        let mut ctx = WalkCtx {
            root,
            opts,
            visited: &mut visited,
            dirs: &mut dirs,
            entries: &mut entries,
            allowed: &allowed,
            home: home.clone(),
        };
        walk(&mut ctx, root, 0, 0);
    }

    let mut tools = Vec::new();
    let mut claimed_files: HashSet<PathBuf> = HashSet::new();

    // AppImages first (high confidence, always).
    let mut appimage_list: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (dir, info) in &dirs {
        for p in &info.appimages {
            appimage_list.push((dir.clone(), p.clone()));
        }
    }
    for (dir, path) in appimage_list {
        let root = owning_root(&path, &opts.roots);
        let name = file_stem_name(&path);
        let (owner, repo, remote) = github_from_dir(&dir, dirs.get(&dir));
        let mut tags = vec!["appimage".into()];
        if owner.is_some() {
            tags.push("github".into());
        }
        if owner.is_none() && !opts.index_local_apps() {
            continue;
        }
        let tool = Tool {
            id: stable_id(ToolKind::Appimage.as_str(), &path.to_string_lossy()),
            name,
            path: path.to_string_lossy().into_owned(),
            kind: ToolKind::Appimage,
            github_owner: owner,
            github_repo: repo,
            remote_url: remote,
            description: dirs.get(&dir).and_then(|d| d.description.clone()),
            icon_path: dirs
                .get(&dir)
                .and_then(|d| d.icon_path.as_ref().map(|p| p.to_string_lossy().into_owned())),
            launch_command: quote_if_needed(&path.to_string_lossy()),
            launch_mode: LaunchMode::Gui,
            confidence_score: CONFIDENCE_HIGH_APPIMAGE,
            trusted: true,
            favorite: false,
            tags,
            last_seen: last_seen.clone(),
            source_scan_root: root,
            ..Default::default()
        };
        claimed_files.insert(path);
        tools.push(tool);
    }

    // macOS .app bundles
    let mut bundle_list: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (dir, info) in &dirs {
        for p in &info.app_bundles {
            bundle_list.push((dir.clone(), p.clone()));
        }
    }
    for (dir, path) in bundle_list {
        let root = owning_root(&path, &opts.roots);
        let name = file_stem_name(&path);
        let (owner, repo, remote) = github_from_dir(&dir, dirs.get(&dir));
        let mut tags = vec!["app".into()];
        if owner.is_some() {
            tags.push("github".into());
        }
        if owner.is_none() && !opts.index_local_apps() {
            continue;
        }
        tools.push(Tool {
            id: stable_id(ToolKind::Binary.as_str(), &path.to_string_lossy()),
            name,
            path: path.to_string_lossy().into_owned(),
            kind: ToolKind::Binary,
            github_owner: owner,
            github_repo: repo,
            remote_url: remote,
            description: dirs.get(&dir).and_then(|d| d.description.clone()),
            icon_path: dirs
                .get(&dir)
                .and_then(|d| d.icon_path.as_ref().map(|p| p.to_string_lossy().into_owned())),
            launch_command: quote_if_needed(&path.to_string_lossy()),
            launch_mode: LaunchMode::Gui,
            confidence_score: CONFIDENCE_HIGH_DESKTOP,
            trusted: true,
            favorite: false,
            tags,
            last_seen: last_seen.clone(),
            source_scan_root: root,
            ..Default::default()
        });
        claimed_files.insert(path);
    }

    // .desktop entries with Exec pointing at an existing file.
    let mut desktop_list: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (dir, info) in &dirs {
        for p in &info.desktops {
            desktop_list.push((dir.clone(), p.clone()));
        }
    }
    for (_dir, path) in desktop_list {
        if !opts.index_local_apps() {
            continue;
        }
        if let Some(tool) = tool_from_desktop(&path, &opts.roots, &last_seen) {
            claimed_files.insert(path);
            tools.push(tool);
        }
    }

    // GitHub git repos.
    let mut repo_dirs: Vec<PathBuf> = dirs
        .iter()
        .filter(|(_, i)| i.git_origin.is_some())
        .map(|(p, _)| p.clone())
        .collect();
    repo_dirs.sort();
    for dir in repo_dirs {
        let info = dirs.get(&dir).expect("dir present");
        let origin = info.git_origin.as_deref().unwrap_or("");
        let parsed = parse_github_remote(origin);
        if parsed.is_none() && !opts.include_other_git {
            continue;
        }
        let from_github = parsed.is_some();
        let (owner, repo) = parsed.unwrap_or_else(|| {
            let name = dir
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "repo".into());
            (String::new(), name)
        });
        let (launch_command, launch_mode) = launch_for_dir(&dir, info, &mut claimed_files);
        let name = if repo.is_empty() {
            dir.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| owner.clone())
        } else {
            repo.clone()
        };
        let mut tags = vec!["repo".into()];
        if from_github {
            tags.push("github".into());
        }
        tags.extend(language_tags(info));
        tools.push(Tool {
            id: stable_id(ToolKind::Repo.as_str(), &dir.to_string_lossy()),
            name,
            path: dir.to_string_lossy().into_owned(),
            kind: ToolKind::Repo,
            github_owner: if owner.is_empty() { None } else { Some(owner) },
            github_repo: if repo.is_empty() { None } else { Some(repo) },
            remote_url: if origin.is_empty() { None } else { Some(origin.to_string()) },
            description: info.description.clone(),
            icon_path: info
                .icon_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            launch_command,
            launch_mode,
            confidence_score: CONFIDENCE_HIGH_GIT,
            trusted: true,
            favorite: false,
            tags,
            last_seen: last_seen.clone(),
            source_scan_root: owning_root(&dir, &opts.roots),
            ..Default::default()
        });
    }

    // Release-style directories: README with GitHub URL + executable, no git origin.
    let mut release_dirs: Vec<PathBuf> = dirs
        .iter()
        .filter(|(_, i)| {
            i.git_origin.is_none()
                && i.has_readme
                && !i.github_from_text.is_empty()
                && (!i.peek_binaries.is_empty()
                    || !i.binaries.is_empty()
                    || !i.scripts.is_empty()
                    || !i.appimages.is_empty())
        })
        .map(|(p, _)| p.clone())
        .collect();
    release_dirs.sort();
    for dir in release_dirs {
        if tools.iter().any(|t| t.path == dir.to_string_lossy()) {
            continue;
        }
        let info = dirs.get(&dir).expect("dir present");
        let Some((owner, repo)) = preferred_github(&dir, &info.github_from_text) else {
            continue;
        };
        let (launch_command, launch_mode) = launch_for_dir(&dir, info, &mut claimed_files);
        let name = if repo.is_empty() {
            dir.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "tool".into())
        } else {
            repo.clone()
        };
        tools.push(Tool {
            id: stable_id(ToolKind::Repo.as_str(), &dir.to_string_lossy()),
            name,
            path: dir.to_string_lossy().into_owned(),
            kind: ToolKind::Repo,
            github_owner: if owner.is_empty() { None } else { Some(owner.clone()) },
            github_repo: if repo.is_empty() { None } else { Some(repo.clone()) },
            remote_url: Some(format!("https://github.com/{owner}/{repo}")),
            description: info.description.clone(),
            icon_path: info
                .icon_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            launch_command,
            launch_mode,
            confidence_score: CONFIDENCE_HIGH_RELEASE,
            trusted: true,
            favorite: false,
            tags: vec!["repo".into(), "github".into(), "release".into()],
            last_seen: last_seen.clone(),
            source_scan_root: owning_root(&dir, &opts.roots),
            ..Default::default()
        });
    }

    // Medium: manifests with GitHub URL, not already a repo tool.
    let mut medium_dirs: Vec<PathBuf> = dirs
        .iter()
        .filter(|(_, i)| i.git_origin.is_none() && !i.github_from_text.is_empty() && i.has_manifest)
        .map(|(p, _)| p.clone())
        .collect();
    medium_dirs.sort();
    for dir in medium_dirs {
        if tools.iter().any(|t| t.path == dir.to_string_lossy()) {
            continue;
        }
        let info = dirs.get(&dir).expect("dir present");
        let Some((owner, repo)) = preferred_github(&dir, &info.github_from_text) else {
            continue;
        };
        let (launch_command, launch_mode) = launch_for_dir(&dir, info, &mut claimed_files);
        let name = dir
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| repo.clone());
        let score = if info.has_makefile && !info.peek_binaries.is_empty() {
            CONFIDENCE_MED_BUILD.max(CONFIDENCE_MED_MANIFEST)
        } else {
            CONFIDENCE_MED_MANIFEST
        };
        tools.push(Tool {
            id: stable_id(ToolKind::Repo.as_str(), &dir.to_string_lossy()),
            name,
            path: dir.to_string_lossy().into_owned(),
            kind: ToolKind::Repo,
            github_owner: Some(owner.clone()),
            github_repo: Some(repo.clone()),
            remote_url: Some(format!("https://github.com/{owner}/{repo}")),
            description: info.description.clone(),
            icon_path: info
                .icon_path
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
            launch_command,
            launch_mode,
            confidence_score: score,
            trusted: false,
            favorite: false,
            tags: vec!["repo".into(), "github".into()],
            last_seen: last_seen.clone(),
            source_scan_root: owning_root(&dir, &opts.roots),
            ..Default::default()
        });
    }

    // Scripts with shebang whose directory has GitHub evidence.
    let mut script_list: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (dir, info) in &dirs {
        if info.github_from_text.is_empty() && info.git_origin.is_none() {
            continue;
        }
        for p in &info.scripts {
            script_list.push((dir.clone(), p.clone()));
        }
    }
    for (dir, path) in script_list {
        if claimed_files.contains(&path) {
            continue;
        }
        if tools.iter().any(|t| Path::new(&t.path) == dir.as_path()) {
            continue;
        }
        let info = dirs.get(&dir);
        let (owner, repo, remote) = github_from_dir(&dir, info);
        let name = file_stem_name(&path);
        tools.push(Tool {
            id: stable_id(ToolKind::Script.as_str(), &path.to_string_lossy()),
            name,
            path: path.to_string_lossy().into_owned(),
            kind: ToolKind::Script,
            github_owner: owner,
            github_repo: repo,
            remote_url: remote,
            description: info.and_then(|d| d.description.clone()),
            icon_path: info.and_then(|d| {
                d.icon_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().into_owned())
            }),
            launch_command: quote_if_needed(&path.to_string_lossy()),
            launch_mode: LaunchMode::Terminal,
            confidence_score: CONFIDENCE_MED_SCRIPT,
            trusted: false,
            favorite: false,
            tags: vec!["script".into(), "cli".into()],
            last_seen: last_seen.clone(),
            source_scan_root: owning_root(&path, &opts.roots),
            ..Default::default()
        });
        claimed_files.insert(path);
    }

    // Low-confidence bare executables (Downloads / opt-in).
    if opts.include_unknown_executables {
        let mut bare: Vec<PathBuf> = Vec::new();
        for (dir, info) in &dirs {
            let in_downloads = dir.components().any(|c| c.as_os_str() == "Downloads");
            if !in_downloads {
                continue;
            }
            if !info.github_from_text.is_empty() || info.git_origin.is_some() || info.has_manifest {
                continue;
            }
            for p in info.binaries.iter().chain(info.scripts.iter()) {
                if !claimed_files.contains(p) {
                    bare.push(p.clone());
                }
            }
        }
        for path in bare {
            let name = file_stem_name(&path);
            let kind = if looks_like_script(&path) {
                ToolKind::Script
            } else {
                ToolKind::Binary
            };
            let mode = if kind == ToolKind::Script {
                LaunchMode::Terminal
            } else {
                LaunchMode::Gui
            };
            tools.push(Tool {
                id: stable_id(kind.as_str(), &path.to_string_lossy()),
                name,
                path: path.to_string_lossy().into_owned(),
                kind,
                github_owner: None,
                github_repo: None,
                remote_url: None,
                description: Some("Unknown executable — not linked to GitHub.".into()),
                icon_path: None,
                launch_command: quote_if_needed(&path.to_string_lossy()),
                launch_mode: mode,
                confidence_score: CONFIDENCE_LOW,
                trusted: false,
                favorite: false,
                tags: vec!["untrusted".into(), "unknown".into()],
                last_seen: last_seen.clone(),
                source_scan_root: owning_root(&path, &opts.roots),
                ..Default::default()
            });
        }
    }

    for tool in &mut tools {
        tool.runtime = detect_runtime(tool.kind, Path::new(&tool.path));
        let rt = tool.runtime.as_str();
        if !tool.tags.iter().any(|t| t == rt) {
            tool.tags.push(rt.into());
        }
    }
    mark_duplicates(&mut tools);
    tools.sort_by(|a, b| {
        b.confidence_score
            .partial_cmp(&a.confidence_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    tools
}

struct WalkCtx<'a> {
    root: &'a Path,
    opts: &'a ScanOptions,
    visited: &'a mut HashSet<PathBuf>,
    dirs: &'a mut HashMap<PathBuf, DirInfo>,
    entries: &'a mut u64,
    allowed: &'a [PathBuf],
    home: Option<PathBuf>,
}

fn walk(ctx: &mut WalkCtx<'_>, path: &Path, depth: u32, symlink_depth: u32) {
    if *ctx.entries >= ctx.opts.max_entries || depth > ctx.opts.max_depth {
        return;
    }
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !ctx.visited.insert(real) {
        return;
    }
    *ctx.entries += 1;

    let md = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return,
    };
    let is_symlink = md.file_type().is_symlink();
    let extra_link = u32::from(is_symlink);
    let next_link = symlink_depth.saturating_add(extra_link);
    if is_symlink && symlink_depth >= ctx.opts.max_symlink_depth {
        return;
    }

    if md.file_type().is_dir() || (is_symlink && path.is_dir()) {
        if path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("app"))
        {
            if let Some(parent) = path.parent() {
                ctx.dirs
                    .entry(parent.to_path_buf())
                    .or_default()
                    .app_bundles
                    .push(path.to_path_buf());
            }
            return;
        }
        if is_excluded_dir(path) {
            // Still note .git on the parent without traversing.
            if path.file_name().and_then(|s| s.to_str()) == Some(".git") {
                if let Some(parent) = path.parent() {
                    let info = ctx.dirs.entry(parent.to_path_buf()).or_default();
                    if info.git_origin.is_none() {
                        info.git_origin = read_origin_from_git_dir(parent);
                    }
                }
            }
            return;
        }
        if should_skip_dir(path, ctx.root, ctx.allowed) {
            return;
        }
        inspect_dir(path, ctx.opts, ctx.dirs);
        let stop_children = ctx
            .dirs
            .get(path)
            .is_some_and(|d| d.has_git);
        let rd = match fs::read_dir(path) {
            Ok(rd) => rd,
            Err(_) => return,
        };
        for ent in rd.flatten() {
            let child = ent.path();
            if stop_children && child.is_dir() {
                continue;
            }
            if child.is_dir()
                && !should_descend(path, &child, ctx.root, ctx.allowed, ctx.home.as_deref())
            {
                continue;
            }
            walk(ctx, &child, depth + 1, next_link);
        }
        return;
    }

    if md.file_type().is_file() || (is_symlink && path.is_file()) {
        if is_symlink && symlink_depth >= ctx.opts.max_symlink_depth {
            return;
        }
        if path.file_name().and_then(|s| s.to_str()) == Some(".DS_Store") {
            return;
        }
        record_file(path, ctx.opts, ctx.dirs);
    }
}

fn should_skip_dir(path: &Path, root: &Path, allowed: &[PathBuf]) -> bool {
    if path == root {
        return false;
    }
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let hidden = name.starts_with('.');
    let bulky = matches!(name, "AppData" | "Library" | "Application Data");
    if !hidden && !bulky {
        return false;
    }
    !allowed
        .iter()
        .any(|a| a.starts_with(path) || path.starts_with(a))
}

fn is_excluded_dir(path: &Path) -> bool {
    let comps: Vec<&str> = path
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    for window in comps.windows(2) {
        if window == ["Library", "Caches"] {
            return true;
        }
    }
    for window in comps.windows(3) {
        if window == [".local", "share", "Trash"] {
            return true;
        }
        if window == ["AppData", "Local", "Temp"] {
            return true;
        }
    }
    match path.file_name().and_then(|s| s.to_str()) {
        Some(name) => name_eq_any(name, EXCLUDE_DIR_NAMES),
        None => false,
    }
}

pub fn is_excluded_path(path: &Path) -> bool {
    for ancestor in path.ancestors() {
        if is_excluded_dir(ancestor) {
            return true;
        }
        if ancestor.file_name().and_then(|s| s.to_str()) == Some(".DS_Store") {
            return true;
        }
    }
    false
}

fn inspect_dir(path: &Path, opts: &ScanOptions, dirs: &mut HashMap<PathBuf, DirInfo>) {
    let info = dirs.entry(path.to_path_buf()).or_default();
    let git = path.join(".git");
    if git.exists() {
        info.has_git = true;
        if info.git_origin.is_none() {
            info.git_origin = read_origin_from_git_dir(path);
        }
    }
    for name in [
        "README.md",
        "README",
        "readme.md",
        "README.rst",
        "README.txt",
    ] {
        let p = path.join(name);
        if p.is_file() {
            info.has_readme = true;
            if let Some(text) = read_capped(&p, opts.max_file_bytes) {
                if info.description.is_none() {
                    info.description = first_paragraph(&text);
                }
                for pair in find_github_in_text(&text) {
                    if !info.github_from_text.contains(&pair) {
                        info.github_from_text.push(pair);
                    }
                }
                if info.icon_path.is_none() {
                    info.icon_path = readme_logo(path, &text);
                }
            }
            break;
        }
    }
    for name in ["package.json", "Cargo.toml", "pyproject.toml", "go.mod"] {
        let p = path.join(name);
        if p.is_file() {
            info.has_manifest = true;
            if let Some(text) = read_capped(&p, opts.max_file_bytes) {
                for pair in find_github_in_text(&text) {
                    if !info.github_from_text.contains(&pair) {
                        info.github_from_text.push(pair);
                    }
                }
                if info.description.is_none() {
                    if let Some(d) = manifest_description(&text, name) {
                        info.description = Some(d);
                    }
                }
            }
        }
    }
    if path.join("Makefile").is_file() || path.join("makefile").is_file() {
        info.has_makefile = true;
    }
    if info.peek_binaries.is_empty() {
        info.peek_binaries = peek_binaries(path);
    }
    if info.icon_path.is_none() {
        info.icon_path = find_icon(path);
    }
}

fn record_file(path: &Path, _opts: &ScanOptions, dirs: &mut HashMap<PathBuf, DirInfo>) {
    let Some(parent) = path.parent() else {
        return;
    };
    let info = dirs.entry(parent.to_path_buf()).or_default();
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.ends_with(".appimage") {
        info.appimages.push(path.to_path_buf());
        return;
    }
    if name.ends_with(".desktop") {
        info.desktops.push(path.to_path_buf());
        return;
    }
    if looks_like_script(path) {
        info.scripts.push(path.to_path_buf());
        return;
    }
    if is_executable(path) && looks_like_native_binary(path) {
        info.binaries.push(path.to_path_buf());
    }
}

fn peek_binaries(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for sub in ["target/release", "dist", "bin"] {
        let p = dir.join(sub);
        let Ok(rd) = fs::read_dir(&p) else {
            continue;
        };
        for ent in rd.flatten() {
            let fp = ent.path();
            if fp.is_file() && is_executable(&fp) {
                out.push(fp);
            }
        }
    }
    out
}

/// Repo-relative icon candidates, highest priority first.
pub const ICON_CANDIDATES: &[&str] = &[
    "assets/icon.png",
    "assets/icon.svg",
    "assets/logo.png",
    "assets/logo.svg",
    "assets/images/logo.png",
    "app-icon.png",
    "src-tauri/icons/icon.png",
    "public/icon.png",
    "public/logo.png",
    "static/logo.png",
    "static/icon.png",
    "images/logo.png",
    "img/logo.png",
    "docs/logo.png",
    "docs/images/logo.png",
    "branding/logo.png",
    "media/logo.png",
    "icon.png",
    "icon.svg",
    "logo.png",
    "logo.svg",
    "logo.jpg",
    "logo.jpeg",
    "logo.webp",
];

const BLOCKED_ICON_COMPONENTS: &[&str] = &[
    ".git", ".ssh", ".gnupg", ".aws", ".docker", ".kube", ".netrc",
];

/// First existing candidate under `dir`, then a sibling `.desktop` `Icon=`.
/// Read-only; never follows a `..` path.
pub fn resolve_repo_icon(dir: &Path) -> Option<PathBuf> {
    for rel in ICON_CANDIDATES {
        let p = dir.join(rel);
        if p.is_file() && icon_path_allowed(&p, dir) {
            return Some(p);
        }
    }
    if let Some(p) = named_logo_in_tree(dir) {
        return Some(p);
    }
    desktop_icons_in_dir(dir)
}

fn logo_name_score(name: &str) -> Option<u8> {
    let n = name.to_ascii_lowercase();
    if n.contains("screenshot")
        || n.contains("banner")
        || n.contains("social")
        || n.contains("og-image")
        || n.contains("cover")
        || n.contains("preview")
    {
        return None;
    }
    if n.contains("logo") {
        Some(0)
    } else if n.contains("icon") || n.contains("favicon") {
        Some(1)
    } else if n.contains("mark") || n.contains("brand") {
        Some(2)
    } else {
        None
    }
}

fn named_logo_in_tree(dir: &Path) -> Option<PathBuf> {
    const FOLDERS: &[&str] = &[
        "",
        "static",
        "assets",
        "images",
        "img",
        "docs",
        "public",
        "media",
        "branding",
        "logo",
        "icons",
        "images/logo",
    ];
    let mut ranked: Vec<(u8, PathBuf)> = Vec::new();
    for folder in FOLDERS {
        let base = if folder.is_empty() {
            dir.to_path_buf()
        } else {
            dir.join(folder)
        };
        let Ok(rd) = fs::read_dir(&base) else {
            continue;
        };
        for ent in rd.flatten() {
            let p = ent.path();
            if !p.is_file() || !icon_path_allowed(&p, dir) {
                continue;
            }
            let name = ent.file_name().to_string_lossy().into_owned();
            if let Some(score) = logo_name_score(&name) {
                ranked.push((score, p));
            }
        }
    }
    ranked.sort_by_key(|x| x.0);
    ranked.into_iter().next().map(|x| x.1)
}

fn push_local_image(out: &mut Vec<String>, raw: &str) {
    let u = raw
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .split_whitespace()
        .next()
        .unwrap_or("");
    if u.is_empty()
        || u.starts_with("http://")
        || u.starts_with("https://")
        || u.starts_with("data:")
        || u.starts_with("//")
    {
        return;
    }
    let lower = u.to_ascii_lowercase();
    if !(lower.ends_with(".png")
        || lower.ends_with(".svg")
        || lower.ends_with(".ico")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".webp"))
    {
        return;
    }
    out.push(u.trim_start_matches("./").to_string());
}

fn extract_local_image_refs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        let after = &rest[i + 2..];
        match after.find(')') {
            Some(end) => {
                push_local_image(&mut out, &after[..end]);
                rest = &after[end + 1..];
            }
            None => break,
        }
    }
    for token in ["src=\"", "src='"] {
        let quote = token.chars().last().unwrap();
        let mut search = text;
        while let Some(i) = search.find(token) {
            let after = &search[i + token.len()..];
            match after.find(quote) {
                Some(end) => {
                    push_local_image(&mut out, &after[..end]);
                    search = &after[end + 1..];
                }
                None => break,
            }
        }
    }
    out
}

fn readme_logo(dir: &Path, text: &str) -> Option<PathBuf> {
    let mut ranked: Vec<(u8, PathBuf)> = Vec::new();
    for rel in extract_local_image_refs(text) {
        let p = dir.join(rel);
        if !p.is_file() || !icon_path_allowed(&p, dir) {
            continue;
        }
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let Some(score) = logo_name_score(&name) else {
            continue;
        };
        ranked.push((score, p));
    }
    ranked.sort_by_key(|x| x.0);
    ranked.into_iter().next().map(|x| x.1)
}

fn desktop_icons_in_dir(dir: &Path) -> Option<PathBuf> {
    let rd = fs::read_dir(dir).ok()?;
    for ent in rd.flatten() {
        let p = ent.path();
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.ends_with(".desktop") {
            continue;
        }
        if let Some(icon) = resolve_desktop_icon_file(&p) {
            return Some(icon);
        }
    }
    None
}

fn resolve_desktop_icon_file(desktop: &Path) -> Option<PathBuf> {
    let text = read_capped(desktop, MAX_METADATA_BYTES)?;
    let entry = parse_desktop_entry(&text)?;
    resolve_desktop_icon(desktop, entry.icon.as_deref()?)
}

/// Resolve a `.desktop` `Icon=` value to a png/svg/ico file next to the entry
/// (or an absolute path still under that directory). Theme names without a file
/// are ignored — no icon-theme walk.
pub fn resolve_desktop_icon(desktop_file: &Path, icon_value: &str) -> Option<PathBuf> {
    let icon_value = icon_value.trim().trim_matches('"');
    if icon_value.is_empty() {
        return None;
    }
    let base = desktop_file.parent().unwrap_or(desktop_file);
    let raw = Path::new(icon_value);
    let mut candidates: Vec<PathBuf> = Vec::new();
    if raw.is_absolute() {
        candidates.push(raw.to_path_buf());
    } else {
        candidates.push(base.join(raw));
        if raw.extension().is_none() {
            for ext in ["png", "svg", "ico"] {
                candidates.push(base.join(format!("{icon_value}.{ext}")));
            }
        }
    }
    candidates
        .into_iter()
        .find(|p| p.is_file() && icon_path_allowed(p, base))
}

/// Icons must live under the tool tree, be png/svg/ico, and not sit in secret dotdirs.
pub fn icon_path_allowed(icon: &Path, tool_path: &Path) -> bool {
    use std::path::Component;
    if icon.components().any(|c| matches!(c, Component::ParentDir)) {
        return false;
    }
    let blocked = icon.components().any(|c| {
        c.as_os_str()
            .to_str()
            .is_some_and(|s| BLOCKED_ICON_COMPONENTS.contains(&s))
    });
    if blocked {
        return false;
    }
    let ext = icon
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "svg" | "ico" | "jpg" | "jpeg" | "webp") {
        return false;
    }
    let root = if tool_path.is_dir() {
        tool_path
    } else {
        tool_path.parent().unwrap_or(tool_path)
    };
    crate::paths::is_under(icon, root)
}

fn find_icon(dir: &Path) -> Option<PathBuf> {
    resolve_repo_icon(dir)
}

fn launch_for_dir(
    dir: &Path,
    info: &DirInfo,
    claimed: &mut HashSet<PathBuf>,
) -> (String, LaunchMode) {
    match pick_launch(dir, info, claimed) {
        Some((cmd, mode, file)) => {
            if let Some(p) = file {
                claimed.insert(p);
            }
            (cmd, mode)
        }
        None => (String::new(), LaunchMode::Gui),
    }
}

fn is_junk_launch(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.is_empty() || name.starts_with('.') {
        return true;
    }
    if name.contains("readme")
        || name.contains("license")
        || name.contains("changelog")
        || name.contains("contributing")
    {
        return true;
    }
    if matches!(
        name.as_str(),
        "setup.py" | "conftest.py" | "conf.py" | "makefile" | "gemfile"
    ) {
        return true;
    }
    if name.starts_with("test")
        || name.ends_with("_test")
        || name.contains("_test.")
        || name.contains(".test.")
        || name.ends_with("-test")
    {
        return true;
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "md" | "markdown"
            | "rst"
            | "txt"
            | "so"
            | "dylib"
            | "dll"
            | "a"
            | "lib"
            | "pdb"
            | "rlib"
            | "rmeta"
            | "o"
            | "obj"
            | "pyc"
            | "whl"
    )
}

fn launch_stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn launch_name_rank(path: &Path, hint: &str) -> u8 {
    let stem = launch_stem(path);
    if !hint.is_empty() && stem == hint {
        0
    } else if !hint.is_empty()
        && (stem == format!("{hint}-cli") || stem.starts_with(&format!("{hint}-")))
    {
        1
    } else if matches!(
        stem.as_str(),
        "main" | "cli" | "app" | "run" | "__main__" | "start" | "launch"
    ) {
        2
    } else {
        10
    }
}

fn is_entry_script(path: &Path, hint: &str) -> bool {
    if is_junk_launch(path) {
        return false;
    }
    launch_name_rank(path, hint) <= 2
}

fn python_cmd() -> &'static str {
    if cfg!(windows) {
        "python"
    } else {
        "python3"
    }
}

fn npm_launch(dir: &Path) -> Option<(String, LaunchMode)> {
    let text = read_capped(&dir.join("package.json"), MAX_METADATA_BYTES)?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    if let Some(bin) = v.get("bin") {
        if let Some(s) = bin.as_str().map(str::trim).filter(|s| !s.is_empty()) {
            return Some((
                format!("node {}", quote_if_needed(s)),
                LaunchMode::Terminal,
            ));
        }
        if let Some(map) = bin.as_object() {
            for val in map.values() {
                if let Some(s) = val.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    return Some((
                        format!("node {}", quote_if_needed(s)),
                        LaunchMode::Terminal,
                    ));
                }
            }
        }
    }
    if v.get("scripts")
        .and_then(|s| s.get("start"))
        .and_then(|s| s.as_str())
        .is_some()
    {
        return Some(("npm start".into(), LaunchMode::Terminal));
    }
    None
}

fn manifest_launch(dir: &Path) -> Option<(String, LaunchMode, Option<PathBuf>)> {
    if dir.join("project.godot").is_file() {
        return Some(("godot --path .".into(), LaunchMode::Gui, None));
    }
    if dir.join("Cargo.toml").is_file() {
        return Some(("cargo run".into(), LaunchMode::Terminal, None));
    }
    if dir.join("package.json").is_file() {
        if let Some((cmd, mode)) = npm_launch(dir) {
            return Some((cmd, mode, None));
        }
    }
    if dir.join("go.mod").is_file() {
        return Some(("go run .".into(), LaunchMode::Terminal, None));
    }
    if dir.join("main.py").is_file() {
        return Some((
            format!("{} main.py", python_cmd()),
            LaunchMode::Terminal,
            None,
        ));
    }
    None
}

fn pick_launch(
    dir: &Path,
    info: &DirInfo,
    claimed: &HashSet<PathBuf>,
) -> Option<(String, LaunchMode, Option<PathBuf>)> {
    let hint = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let hint = hint.trim_end_matches(".git").to_string();

    for p in &info.appimages {
        if !claimed.contains(p) && !is_junk_launch(p) {
            return Some((
                quote_if_needed(&p.to_string_lossy()),
                LaunchMode::Gui,
                Some(p.clone()),
            ));
        }
    }

    let mut natives: Vec<PathBuf> = info
        .peek_binaries
        .iter()
        .chain(info.binaries.iter())
        .filter(|p| {
            !claimed.contains(p) && !is_junk_launch(p) && looks_like_native_binary(p)
        })
        .cloned()
        .collect();
    natives.sort_by_key(|p| launch_name_rank(p, &hint));
    if let Some(p) = natives.into_iter().next() {
        return Some((
            quote_if_needed(&p.to_string_lossy()),
            LaunchMode::Gui,
            Some(p),
        ));
    }

    if dir.join("project.godot").is_file() {
        return Some(("godot --path .".into(), LaunchMode::Gui, None));
    }

    let mut scripts: Vec<PathBuf> = info
        .scripts
        .iter()
        .filter(|p| !claimed.contains(p) && is_entry_script(p, &hint))
        .cloned()
        .collect();
    scripts.sort_by_key(|p| launch_name_rank(p, &hint));
    if let Some(p) = scripts.into_iter().next() {
        return Some((
            quote_if_needed(&p.to_string_lossy()),
            LaunchMode::Terminal,
            Some(p),
        ));
    }

    manifest_launch(dir)
}

fn preferred_github(dir: &Path, pairs: &[(String, String)]) -> Option<(String, String)> {
    if pairs.is_empty() {
        return None;
    }
    let name = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let name = name.trim_end_matches(".git");
    let mut unique: Vec<(String, String)> = Vec::new();
    for p in pairs {
        if !unique.iter().any(|u| u == p) {
            unique.push(p.clone());
        }
    }
    if let Some(hit) = unique
        .iter()
        .find(|(_, r)| r.eq_ignore_ascii_case(name))
    {
        return Some(hit.clone());
    }
    if unique.len() == 1 {
        return unique.pop();
    }
    None
}

fn github_from_dir(dir: &Path, info: Option<&DirInfo>) -> (Option<String>, Option<String>, Option<String>) {
    let Some(info) = info else {
        return (None, None, None);
    };
    if let Some(origin) = &info.git_origin {
        if let Some((o, r)) = parse_github_remote(origin) {
            return (Some(o), Some(r), Some(origin.clone()));
        }
    }
    if let Some((o, r)) = preferred_github(dir, &info.github_from_text) {
        return (
            Some(o.clone()),
            Some(r.clone()),
            Some(format!("https://github.com/{o}/{r}")),
        );
    }
    (None, None, None)
}

fn language_tags(info: &DirInfo) -> Vec<String> {
    let mut t = Vec::new();
    if info.has_makefile {
        t.push("make".into());
    }
    t
}

fn tool_from_desktop(path: &Path, roots: &[PathBuf], last_seen: &str) -> Option<Tool> {
    let text = read_capped(path, MAX_METADATA_BYTES)?;
    let entry = parse_desktop_entry(&text)?;
    let exec_raw = entry.exec.as_deref()?;
    let argv = split_exec(exec_raw);
    let bin = argv.first()?;
    let bin_path = PathBuf::from(bin);
    let resolved = if bin_path.is_absolute() {
        bin_path
    } else {
        which(bin).unwrap_or(bin_path)
    };
    if !resolved.exists() && !Path::new(bin).exists() {
        // Still accept if the first token looks like a command in PATH we couldn't resolve
        // in this environment; require existence for high-confidence.
        return None;
    }
    let name = entry
        .name
        .clone()
        .unwrap_or_else(|| file_stem_name(path));
    let terminal = entry.terminal;
    let comment = entry.comment;
    let icon = entry
        .icon
        .as_deref()
        .and_then(|i| resolve_desktop_icon(path, i))
        .map(|p| p.to_string_lossy().into_owned());
    Some(Tool {
        id: stable_id(ToolKind::DesktopEntry.as_str(), &path.to_string_lossy()),
        name,
        path: path.to_string_lossy().into_owned(),
        kind: ToolKind::DesktopEntry,
        github_owner: None,
        github_repo: None,
        remote_url: None,
        description: comment,
        icon_path: icon,
        launch_command: exec_raw.to_string(),
        launch_mode: if terminal {
            LaunchMode::Terminal
        } else {
            LaunchMode::Gui
        },
        confidence_score: CONFIDENCE_HIGH_DESKTOP,
        trusted: true,
        favorite: false,
        tags: vec!["desktop-entry".into()],
        last_seen: last_seen.to_string(),
        source_scan_root: owning_root(path, roots),
        ..Default::default()
    })
}

#[derive(Default)]
struct DesktopFields {
    name: Option<String>,
    comment: Option<String>,
    exec: Option<String>,
    icon: Option<String>,
    terminal: bool,
}

fn parse_desktop_entry(text: &str) -> Option<DesktopFields> {
    let mut in_entry = false;
    let mut f = DesktopFields::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line.eq_ignore_ascii_case("[Desktop Entry]");
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim();
            let val = line[eq + 1..].trim();
            match key {
                "Name" => f.name = Some(val.to_string()),
                "Comment" => f.comment = Some(val.to_string()),
                "Exec" => f.exec = Some(val.to_string()),
                "Icon" => f.icon = Some(val.to_string()),
                "Terminal" => f.terminal = val.eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
    }
    f.exec.as_ref()?;
    Some(f)
}

pub fn split_exec(exec: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut chars = exec.chars().peekable();
    let mut in_quote = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_quote => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                }
            }
            '"' => in_quote = !in_quote,
            c if c.is_whitespace() && !in_quote => {
                if !cur.is_empty() {
                    args.push(std::mem::take(&mut cur));
                }
            }
            '%' if !in_quote => {
                match chars.peek().copied() {
                    Some('%') => {
                        chars.next();
                        cur.push('%');
                    }
                    Some(code) if "fFuUdDnNickvm".contains(code) => {
                        chars.next();
                        if !cur.is_empty() {
                            args.push(std::mem::take(&mut cur));
                        }
                    }
                    _ => cur.push('%'),
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        args.push(cur);
    }
    args
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn owning_root(path: &Path, roots: &[PathBuf]) -> String {
    roots
        .iter()
        .filter(|r| path.starts_with(r))
        .max_by_key(|r| r.as_os_str().len())
        .map(|r| r.to_string_lossy().into_owned())
        .unwrap_or_else(|| {
            path.parent()
                .unwrap_or(path)
                .to_string_lossy()
                .into_owned()
        })
}

fn file_stem_name(path: &Path) -> String {
    path.file_stem()
        .or_else(|| path.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "tool".into())
}

fn quote_if_needed(s: &str) -> String {
    if s.chars()
        .any(|c| c.is_whitespace() || "\"'\\".contains(c))
    {
        let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    } else {
        s.to_string()
    }
}

fn read_capped(path: &Path, cap: u64) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > cap {
        return None;
    }
    fs::read_to_string(path).ok()
}

fn first_paragraph(text: &str) -> Option<String> {
    let mut buf = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#')
            || t.starts_with("<<<<<<<")
            || t.starts_with(">>>>>>>")
            || t == "======="
            || t.starts_with('<')
            || t.starts_with("![")
            || t.starts_with("[![")
            || t.starts_with("[!")
        {
            continue;
        }
        if t.is_empty() {
            if !buf.is_empty() {
                break;
            }
            continue;
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(t);
        if buf.len() > 280 {
            buf.truncate(277);
            buf.push_str("...");
            break;
        }
    }
    let buf: String = buf
        .chars()
        .filter(|c| *c != '<' && *c != '>')
        .collect();
    let buf = buf.trim().to_string();
    if buf.is_empty() {
        None
    } else {
        Some(buf)
    }
}

fn manifest_description(text: &str, name: &str) -> Option<String> {
    if name == "package.json" {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(text) {
            return v.get("description").and_then(|d| d.as_str()).map(str::to_string);
        }
    }
    for line in text.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("description") {
            let rest = rest.trim().trim_start_matches('=').trim().trim_matches('"');
            if !rest.is_empty() {
                return Some(rest.to_string());
            }
        }
    }
    None
}

pub fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

fn looks_like_script(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
        if matches!(
            ext.to_ascii_lowercase().as_str(),
            "bat" | "cmd" | "ps1" | "sh"
        ) {
            return true;
        }
    }
    let mut buf = [0u8; 2];
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    matches!(f.read(&mut buf), Ok(2) if buf == *b"#!")
}

fn looks_like_native_binary(path: &Path) -> bool {
    let mut buf = [0u8; 4];
    let Ok(mut f) = File::open(path) else {
        return false;
    };
    if f.read(&mut buf).ok() != Some(4) {
        return false;
    }
    matches!(
        &buf,
        b"\x7fELF"
            | [0xfe, 0xed, 0xfa, 0xce]
            | [0xce, 0xfa, 0xed, 0xfe]
            | [0xcf, 0xfa, 0xed, 0xfe]
            | [0xfe, 0xed, 0xfa, 0xcf]
            | [b'M', b'Z', _, _]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exclude_node_modules_and_git_objects() {
        assert!(is_excluded_path(Path::new(
            "/home/me/proj/node_modules/leftpad/index.js"
        )));
        assert!(is_excluded_path(Path::new(
            "/home/me/proj/.git/objects/pack/foo"
        )));
        assert!(is_excluded_path(Path::new(
            "/home/me/.local/share/Trash/files/x"
        )));
        assert!(is_excluded_path(Path::new("/home/me/proj/vendor/serde/src/lib.rs")));
        assert!(is_excluded_path(Path::new(
            "/Users/me/Library/Caches/com.foo/tmp"
        )));
        assert!(is_excluded_path(Path::new(
            "C:/Users/me/AppData/Local/Temp/x"
        )));
        assert!(is_excluded_path(Path::new("/home/me/proj/.venv/bin/python")));
        assert!(is_excluded_path(Path::new("/home/me/proj/target/debug/foo")));
        assert!(!is_excluded_path(Path::new("/home/me/proj/src/main.rs")));
    }

    #[test]
    fn skip_hidden_except_allowed_local_bin() {
        let home = Path::new("/home/me");
        let allowed = [home.join(".local").join("bin")];
        assert!(should_skip_dir(&home.join(".cache"), home, &allowed));
        assert!(!should_skip_dir(&home.join(".local"), home, &allowed));
        assert!(!should_skip_dir(
            &home.join(".local").join("bin"),
            home,
            &allowed
        ));
        assert!(should_skip_dir(&home.join(".npm"), home, &allowed));
        assert!(!should_descend(
            &home.join(".local"),
            &home.join(".local").join("share"),
            home,
            &allowed,
            Some(home),
        ));
        assert!(should_descend(
            &home.join(".local"),
            &home.join(".local").join("bin"),
            home,
            &allowed,
            Some(home),
        ));
        assert!(!should_descend(
            home,
            &home.join("Pictures"),
            home,
            &allowed,
            Some(home),
        ));
    }

    #[test]
    fn skips_media_dirs_and_finds_documents_github() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let home = std::env::temp_dir().join(format!("gitdock-scan-home-{nanos}"));
        fs::create_dir_all(home.join("Pictures").join("album")).unwrap();
        fs::write(
            home.join("Pictures").join("album").join("photo.png"),
            b"img",
        )
        .unwrap();
        fs::create_dir_all(home.join("Documents").join("GitHub").join("hello").join(".git")).unwrap();
        fs::write(
            home.join("Documents")
                .join("GitHub")
                .join("hello")
                .join(".git")
                .join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
        )
        .unwrap();
        let tools = scan(&ScanOptions {
            roots: vec![home.clone()],
            include_unknown_executables: false,
            home: Some(home.clone()),
            ..ScanOptions::default()
        });
        assert!(
            tools.iter().any(|t| t.github_repo.as_deref() == Some("hello")),
            "expected Documents/GitHub clone, got {tools:?}"
        );
        assert!(
            tools.iter().all(|t| !t.path.contains("Pictures")),
            "must not index Pictures"
        );
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn github_only_scan_tracks_git_and_skips_other_local() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let home = std::env::temp_dir().join(format!("gitdock-ghonly-{nanos}"));
        fs::create_dir_all(home.join("Projects").join("hello").join(".git")).unwrap();
        fs::write(
            home.join("Projects")
                .join("hello")
                .join(".git")
                .join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
        )
        .unwrap();
        fs::create_dir_all(home.join("Projects").join("gitlab").join(".git")).unwrap();
        fs::write(
            home.join("Projects")
                .join("gitlab")
                .join(".git")
                .join("config"),
            "[remote \"origin\"]\n\turl = https://gitlab.com/acme/other.git\n",
        )
        .unwrap();
        fs::create_dir_all(home.join("Downloads")).unwrap();
        fs::write(home.join("Downloads").join("Bare.AppImage"), b"stub").unwrap();
        let gh_only = scan(&ScanOptions {
            roots: vec![home.join("Projects"), home.join("Downloads")],
            ..ScanOptions::default()
        });
        assert!(
            gh_only.iter().any(|t| t.github_repo.as_deref() == Some("hello")),
            "expected GitHub .git clone, got {gh_only:?}"
        );
        assert!(
            gh_only.iter().all(|t| t.github_repo.as_deref() != Some("other")),
            "gitlab origin must be skipped by default"
        );
        assert!(
            gh_only.iter().all(|t| t.kind != ToolKind::Appimage),
            "bare AppImage must be skipped when GitHub-only"
        );
        let with_extras = scan(&ScanOptions {
            roots: vec![home.join("Projects"), home.join("Downloads")],
            include_other_git: true,
            include_local_apps: true,
            github_only: true,
            ..ScanOptions::default()
        });
        assert!(with_extras.iter().any(|t| t.path.contains("gitlab")));
        assert!(with_extras.iter().any(|t| t.kind == ToolKind::Appimage));
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn finds_github_repo_outside_named_project_folders() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let home = std::env::temp_dir().join(format!("gitdock-unlisted-{nanos}"));
        fs::create_dir_all(home.join("mytool")).unwrap();
        fs::write(
            home.join("mytool").join("Cargo.toml"),
            "[package]\nname = \"mytool\"\nrepository = \"https://github.com/acme/mytool\"\n",
        )
        .unwrap();
        fs::create_dir_all(home.join("company").join("cli").join(".git")).unwrap();
        fs::write(
            home.join("company").join("cli").join(".git").join("config"),
            "[remote \"origin\"]\n\turl = git@github.com:acme/cli.git\n",
        )
        .unwrap();
        let allowed: [PathBuf; 0] = [];
        assert!(should_descend(
            &home,
            &home.join("mytool"),
            &home,
            &allowed,
            Some(home.as_path()),
        ));
        assert!(should_descend(
            &home,
            &home.join("company"),
            &home,
            &allowed,
            Some(home.as_path()),
        ));
        let tools = scan(&ScanOptions {
            roots: vec![home.clone()],
            home: Some(home.clone()),
            ..ScanOptions::default()
        });
        assert!(
            tools
                .iter()
                .any(|t| t.github_repo.as_deref() == Some("mytool")),
            "expected ~/mytool from Cargo.toml repository, got {tools:?}"
        );
        assert!(
            tools.iter().any(|t| t.github_repo.as_deref() == Some("cli")),
            "expected ~/company/cli git clone, got {tools:?}"
        );
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn icon_candidates_priority_and_fallback() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("gitdock-icon-{nanos}"));
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(dir.join("docs").join("logo.png"), b"docs").unwrap();
        fs::write(dir.join("assets").join("logo.png"), b"logo").unwrap();
        fs::write(dir.join("assets").join("icon.png"), b"icon").unwrap();
        let hit = resolve_repo_icon(&dir).expect("icon");
        assert!(hit.ends_with("icon.png"), "{hit:?}");
        assert!(hit.to_string_lossy().contains("assets"));
        assert!(icon_path_allowed(&hit, &dir));
        let empty = dir.join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(resolve_repo_icon(&empty).is_none());
        let secret = dir.join(".ssh").join("id.png");
        fs::create_dir_all(secret.parent().unwrap()).unwrap();
        fs::write(&secret, b"no").unwrap();
        assert!(!icon_path_allowed(&secret, &dir));
        let slip = dir.join("assets").join("..").join("icon.png");
        assert!(!icon_path_allowed(&slip, &dir));
        let desk_dir = dir.join("desk");
        fs::create_dir_all(&desk_dir).unwrap();
        fs::write(desk_dir.join("mark.png"), b"png").unwrap();
        fs::write(
            desk_dir.join("app.desktop"),
            "[Desktop Entry]\nType=Application\nName=App\nExec=/bin/true\nIcon=mark\n",
        )
        .unwrap();
        let from_name = resolve_desktop_icon(&desk_dir.join("app.desktop"), "mark").expect("name");
        assert!(from_name.ends_with("mark.png"), "{from_name:?}");
        let from_repo = resolve_repo_icon(&desk_dir).expect("desktop fallback");
        assert!(from_repo.ends_with("mark.png"), "{from_repo:?}");
        assert!(resolve_desktop_icon(&desk_dir.join("app.desktop"), "../.ssh/id.png").is_none());
        let readme_dir = dir.join("readme-logo");
        fs::create_dir_all(readme_dir.join("static")).unwrap();
        fs::write(readme_dir.join("static").join("subfinder-logo.png"), b"logo").unwrap();
        let from_md = readme_logo(
            &readme_dir,
            "<h1><img src=\"static/subfinder-logo.png\"></h1>\n",
        )
        .expect("readme img");
        assert!(
            from_md.ends_with("subfinder-logo.png"),
            "{from_md:?}"
        );
        let named = named_logo_in_tree(&readme_dir).expect("named");
        assert!(named.ends_with("subfinder-logo.png"), "{named:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn preferred_github_ignores_noisy_readme_mentions() {
        let dir = Path::new("/home/me/Projects/hello");
        let one = vec![("acme".into(), "hello".into())];
        assert_eq!(
            preferred_github(dir, &one),
            Some(("acme".into(), "hello".into()))
        );
        let many = vec![
            ("other".into(), "leftpad".into()),
            ("acme".into(), "hello".into()),
            ("mirror".into(), "hello-fork".into()),
        ];
        assert_eq!(
            preferred_github(dir, &many),
            Some(("acme".into(), "hello".into()))
        );
        let noisy = vec![
            ("a".into(), "one".into()),
            ("b".into(), "two".into()),
        ];
        assert_eq!(preferred_github(dir, &noisy), None);
    }

    #[test]
    fn pick_launch_skips_docs_and_random_python() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let home = std::env::temp_dir().join(format!("gitdock-launch-{nanos}"));
        let repo = home.join("Projects").join("hello");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::write(
            repo.join(".git").join("config"),
            "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
        )
        .unwrap();
        fs::write(repo.join("README.md"), "# hello\n\nA tool.\n").unwrap();
        fs::write(repo.join("helper.py"), "#!/usr/bin/env python3\nprint('no')\n").unwrap();
        fs::write(repo.join("setup.py"), "#!/usr/bin/env python3\nprint('setup')\n").unwrap();
        fs::write(
            repo.join("Cargo.toml"),
            "[package]\nname = \"hello\"\nrepository = \"https://github.com/acme/hello\"\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for name in ["helper.py", "setup.py"] {
                let p = repo.join(name);
                let mut perms = fs::metadata(&p).unwrap().permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&p, perms).unwrap();
            }
        }
        let tools = scan(&ScanOptions {
            roots: vec![home.clone()],
            home: Some(home.clone()),
            ..ScanOptions::default()
        });
        let hit = tools
            .iter()
            .find(|t| t.github_repo.as_deref() == Some("hello"))
            .expect("hello repo");
        let cmd = hit.launch_command.to_ascii_lowercase();
        assert!(
            !cmd.contains("helper.py") && !cmd.contains("setup.py") && !cmd.contains("readme"),
            "random python/docs must not be Launch, got {}",
            hit.launch_command
        );
        assert_eq!(hit.launch_command, "cargo run");
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn split_exec_strips_field_codes() {
        let a = split_exec(r#"/usr/bin/foo %F"#);
        assert_eq!(a, vec!["/usr/bin/foo".to_string()]);
        let b = split_exec(r#""/opt/My App/bin" --flag"#);
        assert_eq!(b, vec!["/opt/My App/bin".to_string(), "--flag".to_string()]);
        let c = split_exec(r#"/bin/echo 100%%"#);
        assert_eq!(c, vec!["/bin/echo".to_string(), "100%".to_string()]);
    }

    #[test]
    fn first_paragraph_skips_conflict_html_and_badges() {
        let t = "<<<<<<< HEAD\n=======\n>>>>>>> x\n<h1 align=\"center\">no</h1>\n![logo](static/x.png)\n\nA modern native system monitor.\n";
        assert_eq!(
            first_paragraph(t).as_deref(),
            Some("A modern native system monitor.")
        );
    }
}
