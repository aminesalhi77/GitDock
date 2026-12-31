use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::git::{parse_github_remote, read_origin_from_git_dir, valid_github_component};
use crate::github::{github_get, is_avatar_url};
use crate::hash::stable_id;
use crate::paths::is_under;
use crate::time::now_iso8601;
use crate::tool::{LaunchMode, RunIntent, Runtime, Tool, ToolKind, CONFIDENCE_HIGH_APPIMAGE, CONFIDENCE_LOW};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoverRepo {
    pub owner: String,
    pub repo: String,
    pub description: Option<String>,
    pub stars: u64,
    #[serde(default)]
    pub forks: u64,
    pub language: Option<String>,
    pub license: Option<String>,
    pub html_url: String,
    pub latest_tag: Option<String>,
    pub latest_downloads: u64,
    /// GitHub owner/org avatar. Fetched via `discover_icon`, never loaded in the webview.
    #[serde(default)]
    pub avatar_url: Option<String>,
    /// Watcher count ("Watch" on GitHub). Search results do not carry it; it is filled in
    /// per repo by `repo_watchers`.
    #[serde(default)]
    pub watchers: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub status: String,
    pub bytes: u64,
    pub total: u64,
    pub message: String,
    pub path: Option<String>,
}

impl Default for DownloadProgress {
    fn default() -> Self {
        Self {
            status: "idle".into(),
            bytes: 0,
            total: 0,
            message: String::new(),
            path: None,
        }
    }
}

#[derive(Deserialize)]
struct SearchResponse {
    items: Option<Vec<SearchItem>>,
    message: Option<String>,
}

#[derive(Deserialize)]
struct SearchItem {
    full_name: Option<String>,
    description: Option<String>,
    stargazers_count: Option<u64>,
    forks_count: Option<u64>,
    language: Option<String>,
    html_url: Option<String>,
    license: Option<LicenseField>,
    owner: Option<SearchOwner>,
}

#[derive(Deserialize)]
struct SearchOwner {
    #[serde(default)]
    avatar_url: Option<String>,
}

#[derive(Deserialize)]
struct LicenseField {
    spdx_id: Option<String>,
}

/// True for release notes, catalogs, images, and other non-programs.
pub fn is_metadata_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    const EXTS: &[&str] = &[
        ".json",
        ".txt",
        ".md",
        ".markdown",
        ".rst",
        ".yml",
        ".yaml",
        ".toml",
        ".xml",
        ".csv",
        ".html",
        ".htm",
        ".svg",
        ".png",
        ".jpg",
        ".jpeg",
        ".gif",
        ".webp",
        ".pdf",
        ".asc",
        ".sig",
        ".pem",
        ".pub",
    ];
    if EXTS.iter().any(|e| n.ends_with(e)) {
        return true;
    }
    n.contains("sbom")
        || n.contains("attestation")
        || n.contains("provenance")
        || n.contains(".intoto")
}

/// Names that must never be `exec`'d (catalogs, checksums, archives).
pub fn is_non_executable_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    is_metadata_name(&n) || is_checksum_name(&n) || is_archive_name(&n)
}

pub fn is_checksum_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.contains("sha256")
        || n.contains("sha512")
        || n.contains("checksum")
        || n.ends_with(".sum")
        || n.contains("sha256sums")
}

fn is_archive_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".tar.gz") || n.ends_with(".tgz") || n.ends_with(".tar.xz") || n.ends_with(".zip")
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn rate_limit_err() -> Error {
    Error::new(
        "GitHub API rate limit exceeded. Add an optional token in Settings or wait and retry.",
    )
}

pub fn search_repos(query: &str, category: &str, token: Option<&str>) -> Result<Vec<DiscoverRepo>> {
    let q = query.trim();
    if q.is_empty() {
        return Err(Error::new("enter a search query"));
    }
    if q.len() > 120 {
        return Err(Error::new("search query too long"));
    }
    let encoded = url_encode(&format!("{q}{}", category_qualifier(category)));
    let url = format!("https://api.github.com/search/repositories?q={encoded}&sort=stars&per_page=12");
    let body = github_get(&url, token)?;
    repos_from_search_json(&body)
}

/// Search qualifier for a Discover category chip. Unknown categories add nothing.
pub fn category_qualifier(category: &str) -> &'static str {
    match category {
        "cli" => " topic:cli",
        "appimages" => " appimage",
        "utilities" => " topic:utilities",
        _ => "",
    }
}

/// GitHub search query for "trending": repos created on or after `since` (YYYY-MM-DD)
/// with at least 50 stars, most-starred first. GitHub has no trending API, so this is
/// the closest public equivalent.
pub fn trending_query(category: &str, since: &str) -> String {
    format!("created:>{since} stars:>50{}", category_qualifier(category))
}

/// Trending repos for a category chip (see `trending_query`).
pub fn trending_repos(category: &str, token: Option<&str>, since: &str) -> Result<Vec<DiscoverRepo>> {
    let encoded = url_encode(&trending_query(category, since));
    let url = format!("https://api.github.com/search/repositories?q={encoded}&sort=stars&order=desc&per_page=12");
    let body = github_get(&url, token)?;
    repos_from_search_json(&body)
}

/// The calendar date (YYYY-MM-DD, UTC) that is `days` before the Unix time `now`.
pub fn date_days_ago(now: u64, days: u64) -> String {
    let (y, m, d) = ymd_from_unix(now.saturating_sub(days * 86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

/// Civil (proleptic Gregorian) date of a Unix time in UTC. Howard Hinnant's algorithm.
fn ymd_from_unix(secs: u64) -> (i64, u32, u32) {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe as i64 + era * 400;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Watcher count for one repo. Uses the repo endpoint, which carries `subscribers_count`
/// (the number GitHub shows next to "Watch"). Search results do not include it.
pub fn repo_watchers(owner: &str, repo: &str, token: Option<&str>) -> Result<u64> {
    if !valid_github_component(owner) || !valid_github_component(repo) {
        return Err(Error::new("invalid GitHub owner/repo"));
    }
    #[derive(Deserialize)]
    struct RepoDetail {
        subscribers_count: Option<u64>,
    }
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    let body = github_get(&url, token)?;
    let parsed: RepoDetail = serde_json::from_str(&body)?;
    parsed
        .subscribers_count
        .ok_or_else(|| Error::new("GitHub did not report a watcher count"))
}

/// One repo's watcher count, as returned to the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoWatchers {
    pub owner: String,
    pub repo: String,
    pub watchers: u64,
}

fn repos_from_search_json(body: &str) -> Result<Vec<DiscoverRepo>> {
    let parsed: SearchResponse = serde_json::from_str(body)?;
    if parsed
        .message
        .as_deref()
        .is_some_and(|m| m.to_ascii_lowercase().contains("rate limit"))
    {
        return Err(rate_limit_err());
    }
    let mut out = Vec::new();
    for item in parsed.items.unwrap_or_default() {
        let full = item.full_name.unwrap_or_default();
        let mut parts = full.splitn(2, '/');
        let owner = parts.next().unwrap_or("").to_string();
        let repo = parts.next().unwrap_or("").to_string();
        if !valid_github_component(&owner) || !valid_github_component(&repo) {
            continue;
        }
        let avatar_url = item
            .owner
            .and_then(|o| o.avatar_url)
            .filter(|u| is_avatar_url(u));
        out.push(DiscoverRepo {
            owner: owner.clone(),
            repo: repo.clone(),
            description: item.description,
            stars: item.stargazers_count.unwrap_or(0),
            forks: item.forks_count.unwrap_or(0),
            language: item.language.filter(|s| !s.trim().is_empty()),
            license: item
                .license
                .and_then(|l| l.spdx_id)
                .filter(|s| s != "NOASSERTION"),
            html_url: item
                .html_url
                .unwrap_or_else(|| format!("https://github.com/{owner}/{repo}")),
            latest_tag: None,
            latest_downloads: 0,
            avatar_url,
            watchers: None,
        });
    }
    Ok(out)
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
        #[cfg(target_os = "windows")]
        {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

pub fn tool_from_download(path: &Path, owner: &str, repo: &str, description: Option<String>) -> Tool {
    let name = path
        .file_stem()
        .or_else(|| path.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| repo.to_string());
    let lower = path.to_string_lossy().to_ascii_lowercase();
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    let data_file = !path.is_dir() && is_non_executable_name(&fname);
    let (kind, runtime, mode) = if lower.ends_with(".appimage") {
        (ToolKind::Appimage, Runtime::Appimage, LaunchMode::Gui)
    } else if lower.ends_with(".sh") {
        (ToolKind::Script, Runtime::Shell, LaunchMode::Terminal)
    } else {
        (ToolKind::Binary, Runtime::Binary, LaunchMode::Gui)
    };
    let launch = if path.is_dir() || data_file {
        String::new()
    } else {
        quote_path(&path.to_string_lossy())
    };
    Tool {
        id: stable_id(kind.as_str(), &path.to_string_lossy()),
        name,
        path: path.to_string_lossy().into_owned(),
        kind,
        github_owner: Some(owner.into()),
        github_repo: Some(repo.into()),
        remote_url: Some(format!("https://github.com/{owner}/{repo}")),
        description,
        icon_path: None,
        launch_command: launch,
        launch_mode: mode,
        confidence_score: if kind == ToolKind::Appimage {
            CONFIDENCE_HIGH_APPIMAGE
        } else {
            CONFIDENCE_LOW
        },
        trusted: false,
        favorite: false,
        tags: vec!["downloaded".into(), "untrusted".into()],
        last_seen: now_iso8601(),
        source_scan_root: path
            .parent()
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned(),
        runtime,
        intent: if data_file || path.is_dir() {
            RunIntent::Inspect
        } else {
            RunIntent::Unknown
        },
        caveat: if data_file {
            Some(
                "This download is not a program. The latest GitHub release had no installable binary for this OS."
                    .into(),
            )
        } else if path.is_dir() {
            Some("Unpacked archive. No single binary to start — open the folder or GitHub page.".into())
        } else {
            None
        },
        plan_status: if data_file || path.is_dir() {
            "inspect".into()
        } else {
            String::new()
        },
        ..Tool::default()
    }
}

fn quote_path(s: &str) -> String {
    if s.chars().any(|c| c.is_whitespace() || "\"'\\".contains(c)) {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

pub fn github_clone_url(owner: &str, repo: &str) -> Result<String> {
    if !valid_github_component(owner) || !valid_github_component(repo) {
        return Err(Error::new("invalid GitHub owner/repo"));
    }
    Ok(format!("https://github.com/{owner}/{repo}.git"))
}

pub fn clone_destination(parent: &Path, repo: &str) -> Result<PathBuf> {
    if !valid_github_component(repo) {
        return Err(Error::new("invalid GitHub repo"));
    }
    let dest = parent.join(repo);
    if !is_under(&dest, parent) {
        return Err(Error::new("refusing path outside download folder"));
    }
    Ok(dest)
}

/// One reading from `git clone --progress`. `current` and `total` count objects while
/// receiving or resolving, and files while checking out (`Updating files`). They are not
/// bytes: git does not print byte counts when its stderr is a pipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitProgress {
    pub phase: &'static str,
    pub unit: &'static str,
    pub current: u64,
    pub total: u64,
}

/// The text shown while cloning. Counts are objects or files, never bytes.
pub fn clone_progress_message(p: &GitProgress) -> String {
    let pct = p.current * 100 / p.total;
    format!("{} {pct}% · {} of {} {}", p.phase, p.current, p.total, p.unit)
}

/// Parse the most recent `git clone --progress` line, e.g. `Receiving objects:   1% (92/9148)`.
pub fn parse_git_progress(text: &str) -> Option<GitProgress> {
    let mut best = None;
    for raw in text.split(['\r', '\n']) {
        let line = raw.trim();
        let (phase, unit) = if line.starts_with("Receiving objects:") {
            ("Receiving objects", "objects")
        } else if line.starts_with("Resolving deltas:") {
            ("Resolving deltas", "objects")
        } else if line.starts_with("Updating files:") {
            ("Updating files", "files")
        } else {
            continue;
        };
        let (Some(start), Some(end)) = (line.rfind('('), line.rfind(')')) else {
            continue;
        };
        if end <= start {
            continue;
        }
        let inside = &line[start + 1..end];
        let mut parts = inside.split('/');
        let (Some(a), Some(b)) = (parts.next(), parts.next()) else {
            continue;
        };
        let (Ok(current), Ok(total)) = (
            a.replace(',', "").trim().parse::<u64>(),
            b.replace(',', "").trim().parse::<u64>(),
        ) else {
            continue;
        };
        if total > 0 {
            best = Some(GitProgress {
                phase,
                unit,
                current,
                total,
            });
        }
    }
    best
}

fn git_bin() -> Result<&'static str> {
    if which("git").is_some() {
        return Ok("git");
    }
    #[cfg(windows)]
    {
        if which("git.exe").is_some() {
            return Ok("git.exe");
        }
    }
    Err(Error::new(
        "git is not installed. Install git to clone repositories.",
    ))
}

/// git aborts an HTTP transfer slower than this (bytes/s) for `CLONE_LOW_SPEED_SECS`.
const CLONE_LOW_SPEED_BYTES: u32 = 1000;
const CLONE_LOW_SPEED_SECS: u32 = 30;
/// GitDock kills a clone that prints nothing for this long, even if HTTP trickles.
const CLONE_STALL_SECS: u64 = 120;

/// Arguments for `git clone`. Shallow (latest commit only) so a repo with a long
/// history does not take minutes; `--single-branch` skips the other branches.
pub fn clone_args(url: &str, dest: &Path, token: Option<&str>, http1: bool) -> Vec<String> {
    let mut args = vec![
        "-c".to_string(),
        format!("http.lowSpeedLimit={CLONE_LOW_SPEED_BYTES}"),
        "-c".to_string(),
        format!("http.lowSpeedTime={CLONE_LOW_SPEED_SECS}"),
    ];
    if http1 {
        // Retry transport: some networks and proxies break git's default HTTP/2 transfer.
        args.push("-c".to_string());
        args.push("http.version=HTTP/1.1".to_string());
    }
    if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
        args.push("-c".to_string());
        args.push(format!("http.extraHeader=Authorization: Bearer {t}"));
    }
    args.extend([
        "clone".to_string(),
        "--progress".to_string(),
        "--depth".to_string(),
        "1".to_string(),
        "--single-branch".to_string(),
        url.to_string(),
        dest.to_string_lossy().into_owned(),
    ]);
    args
}

/// `git clone https://github.com/owner/repo.git` into `dest_dir/repo`.
///
/// If the first attempt fails (not a cancel), it is retried once over HTTP/1.1. Some
/// networks and proxies break git's default HTTP/2 transfer; HTTP/1.1 avoids that.
pub fn clone_github_repo(
    owner: &str,
    repo: &str,
    dest_dir: &Path,
    token: Option<&str>,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(&DownloadProgress),
) -> Result<PathBuf> {
    let url = github_clone_url(owner, repo)?;
    let dest = clone_destination(dest_dir, repo)?;
    fs::create_dir_all(dest_dir)?;
    if dest.exists() {
        if let Some(origin) = read_origin_from_git_dir(&dest) {
            if parse_github_remote(&origin) == Some((owner.to_string(), repo.to_string())) {
                on_progress(&DownloadProgress {
                    status: "indexing".into(),
                    bytes: 0,
                    total: 0,
                    message: format!("Already cloned at {}", dest.display()),
                    path: Some(dest.to_string_lossy().into_owned()),
                });
                return Ok(dest);
            }
        }
        return Err(Error::new(format!(
            "{} already exists and is not this repository",
            dest.display()
        )));
    }
    let git = git_bin()?;
    // Clone into a staging folder and rename it into place only after git succeeds. A
    // killed or failed run then never leaves a half-written repo at `dest`, which the
    // "already cloned" check above would otherwise accept as complete.
    let staging = staging_destination(dest_dir, repo)?;
    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    let dest_s = dest.to_string_lossy().into_owned();
    on_progress(&DownloadProgress {
        status: "cloning".into(),
        bytes: 0,
        total: 0,
        message: format!("git clone {url} {}", dest.display()),
        path: Some(dest_s.clone()),
    });
    let first = run_clone(git, &url, &staging, token, cancel, false, &mut on_progress);
    if let Err(first_err) = first {
        if cancel.load(Ordering::SeqCst) || clone_failure_is_permanent(first_err.message()) {
            return Err(first_err);
        }
        on_progress(&DownloadProgress {
            status: "cloning".into(),
            bytes: 0,
            total: 0,
            message: "First attempt failed. Retrying over HTTP/1.1…".into(),
            path: Some(dest_s.clone()),
        });
        run_clone(git, &url, &staging, token, cancel, true, &mut on_progress)?;
    }
    if !staging.join(".git").exists() {
        let _ = fs::remove_dir_all(&staging);
        return Err(Error::new("git clone produced no repository"));
    }
    if dest.exists() {
        let _ = fs::remove_dir_all(&staging);
        return Err(Error::new(format!(
            "{} already exists and is not this repository",
            dest.display()
        )));
    }
    if let Err(e) = fs::rename(&staging, &dest) {
        let _ = fs::remove_dir_all(&staging);
        return Err(Error::new(format!("could not move the clone into place: {e}")));
    }
    on_progress(&DownloadProgress {
        status: "indexing".into(),
        bytes: 0,
        total: 0,
        message: format!("Cloned to {}", dest.display()),
        path: Some(dest_s),
    });
    Ok(dest)
}

/// Hidden folder a clone is written to before it is renamed to its final name.
pub fn staging_destination(parent: &Path, repo: &str) -> Result<PathBuf> {
    if !valid_github_component(repo) {
        return Err(Error::new("invalid GitHub repo"));
    }
    Ok(parent.join(format!(".gitdock-clone-{repo}")))
}

/// True for failures a second attempt cannot fix: a missing or private repo, or a
/// credential or prompt problem. Retrying those only doubles the wait.
pub fn clone_failure_is_permanent(msg: &str) -> bool {
    let m = msg.to_ascii_lowercase();
    m.contains("not found")
        || m.contains("authentication failed")
        || m.contains("could not read username")
        || m.contains("terminal prompts disabled")
        || m.contains("permission denied")
}

/// One `git clone` attempt. Removes the partial folder on failure, cancel, or stall.
#[allow(clippy::too_many_arguments)]
fn run_clone(
    git: &str,
    url: &str,
    dest: &Path,
    token: Option<&str>,
    cancel: &AtomicBool,
    http1: bool,
    on_progress: &mut impl FnMut(&DownloadProgress),
) -> Result<()> {
    let mut cmd = Command::new(git);
    cmd.args(clone_args(url, dest, token, http1))
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| Error::new(format!("git clone failed to start: {e}")))?;
    let (tx, rx) = mpsc::channel::<String>();
    if let Some(mut pipe) = child.stderr.take() {
        thread::spawn(move || {
            let mut buf = [0u8; 2048];
            loop {
                match pipe.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let _ = tx.send(String::from_utf8_lossy(&buf[..n]).into_owned());
                    }
                }
            }
        });
    }
    let mut log = String::new();
    let dest_s = dest.to_string_lossy().into_owned();
    let mut last_output = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_dir_all(dest);
            return Err(Error::new("download cancelled"));
        }
        if last_output.elapsed() > Duration::from_secs(CLONE_STALL_SECS) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_dir_all(dest);
            return Err(Error::new(format!(
                "clone stalled: no data from GitHub for {CLONE_STALL_SECS} s. Retry."
            )));
        }
        while let Ok(chunk) = rx.try_recv() {
            last_output = Instant::now();
            log.push_str(&chunk);
            if log.len() > 12_000 {
                // Keep the tail; cut on a char boundary so multi-byte output cannot panic.
                let mut cut = log.len() - 4_000;
                while !log.is_char_boundary(cut) {
                    cut += 1;
                }
                log = log[cut..].to_string();
            }
            if let Some(p) = parse_git_progress(&log) {
                on_progress(&DownloadProgress {
                    status: "cloning".into(),
                    bytes: p.current,
                    total: p.total,
                    message: clone_progress_message(&p),
                    path: Some(dest_s.clone()),
                });
            }
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let _ = fs::remove_dir_all(dest);
                    let err = log
                        .lines()
                        .rev()
                        .find(|l| !l.trim().is_empty())
                        .unwrap_or("git clone failed");
                    let msg = crate::error::redact_secret(err, token.unwrap_or(""));
                    return Err(Error::new(format!("git clone failed: {msg}")));
                }
                return Ok(());
            }
            Ok(None) => thread::sleep(Duration::from_millis(200)),
            Err(e) => {
                let _ = fs::remove_dir_all(dest);
                return Err(Error::new(e.to_string()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_args_are_shallow_and_bounded() {
        let args = clone_args(
            "https://github.com/o/r.git",
            Path::new("/tmp/r"),
            None,
            false,
        );
        let has = |s: &str| args.iter().any(|a| a == s);
        assert!(has("--depth"));
        assert!(has("--single-branch"));
        assert!(has("http.lowSpeedLimit=1000"));
        assert!(has("http.lowSpeedTime=30"));
        assert!(!args.iter().any(|a| a.contains("Authorization")));
        assert!(!has("http.version=HTTP/1.1"));
        let with_token = clone_args("https://github.com/o/r.git", Path::new("/tmp/r"), Some(" t "), false);
        assert!(with_token.iter().any(|a| a == "http.extraHeader=Authorization: Bearer t"));
        let retry = clone_args("https://github.com/o/r.git", Path::new("/tmp/r"), None, true);
        assert!(retry.iter().any(|a| a == "http.version=HTTP/1.1"));
    }

    #[test]
    fn clone_url_is_github_https() {
        assert_eq!(
            github_clone_url("burntsushi", "ripgrep").unwrap(),
            "https://github.com/burntsushi/ripgrep.git"
        );
        assert!(github_clone_url("../etc", "passwd").is_err());
        assert!(github_clone_url("ok", "has space").is_err());
        let dest = clone_destination(Path::new("/tmp/dl"), "ripgrep").unwrap();
        assert_eq!(dest, Path::new("/tmp/dl/ripgrep"));
    }

    #[test]
    fn git_progress_parses_receiving_objects() {
        let s = "Cloning into 'ripgrep'...\rReceiving objects:  45% (45/100), 1.20 MiB\rReceiving objects: 100% (100/100), done.\n";
        let p = parse_git_progress(s).unwrap();
        assert_eq!((p.phase, p.unit, p.current, p.total), ("Receiving objects", "objects", 100, 100));
        assert_eq!(parse_git_progress("hello"), None);
    }

    #[test]
    fn git_progress_reports_the_checkout_phase_last() {
        // Real piped output for a shallow clone: receiving, then checkout. The latest wins.
        let s = "Receiving objects:   1% (92/9148)\rReceiving objects: 100% (9148/9148), done.\n\
                 Resolving deltas: 100% (538/538), done.\n\
                 Updating files:  40% (3317/8288)\r";
        let p = parse_git_progress(s).unwrap();
        assert_eq!((p.phase, p.unit, p.current, p.total), ("Updating files", "files", 3317, 8288));
    }

    #[test]
    fn clone_progress_message_counts_objects_not_bytes() {
        // Regression: the UI once showed "92 B / 8.9 KB" because git's object count (92 of 9148)
        // was formatted as bytes. The message must name objects and carry no byte units.
        let p = parse_git_progress("Receiving objects:   1% (92/9148)\r").unwrap();
        let msg = clone_progress_message(&p);
        assert_eq!(msg, "Receiving objects 1% · 92 of 9148 objects");
        assert!(!msg.contains(" B") && !msg.contains("iB") && !msg.contains("KB"), "{msg}");
    }

    #[test]
    fn git_progress_skips_lines_it_cannot_read() {
        // A malformed line must not hide a good one before it.
        let s = "Receiving objects: 50% (45/90)\rUpdating files: garbled\r";
        let p = parse_git_progress(s).unwrap();
        assert_eq!((p.phase, p.current, p.total), ("Receiving objects", 45, 90));
    }

    #[test]
    fn url_encode_spaces_as_percent() {
        assert_eq!(url_encode("ripgrep cli"), "ripgrep%20cli");
        assert!(url_encode("a/b").contains("%2F"));
    }

    #[test]
    fn search_json_keeps_avatar_and_long_description() {
        let body = r#"{"items":[{"full_name":"nmap/nmap","description":"Nmap - the Network Mapper. A long description that the UI will clamp to two lines.","stargazers_count":14400,"forks_count":3100,"language":"C","html_url":"https://github.com/nmap/nmap","owner":{"avatar_url":"https://avatars.githubusercontent.com/u/1101227?v=4"}}]}"#;
        let rows = repos_from_search_json(body).unwrap();
        assert_eq!(rows[0].owner, "nmap");
        assert_eq!(rows[0].repo, "nmap");
        assert_eq!(
            rows[0].avatar_url.as_deref(),
            Some("https://avatars.githubusercontent.com/u/1101227?v=4")
        );
        assert!(rows[0].description.as_ref().unwrap().len() > 40);
    }

    #[test]
    fn search_json_drops_non_avatar_urls() {
        let body = r#"{"items":[{"full_name":"acme/tool","owner":{"avatar_url":"https://evil.example/x.png"}}]}"#;
        let rows = repos_from_search_json(body).unwrap();
        assert_eq!(rows[0].repo, "tool");
        assert!(rows[0].avatar_url.is_none());
    }
}

#[cfg(test)]
mod trending_tests {
    use super::*;

    #[test]
    fn dates_come_from_unix_time_in_utc() {
        assert_eq!(date_days_ago(0, 0), "1970-01-01");
        assert_eq!(date_days_ago(951_868_800, 0), "2000-03-01");
        assert_eq!(date_days_ago(1_767_225_600, 0), "2026-01-01");
        // 2026-12-29 09:00 UTC minus 30 days.
        assert_eq!(date_days_ago(1_798_534_800, 30), "2026-11-29");
        // Going back past the epoch clamps instead of wrapping.
        assert_eq!(date_days_ago(10, 30), "1970-01-01");
    }

    #[test]
    fn trending_query_keeps_the_category_and_a_star_floor() {
        assert_eq!(trending_query("all", "2026-11-29"), "created:>2026-11-29 stars:>50");
        assert_eq!(trending_query("cli", "2026-11-29"), "created:>2026-11-29 stars:>50 topic:cli");
        assert_eq!(trending_query("nope", "2026-11-29"), "created:>2026-11-29 stars:>50");
    }

    #[test]
    fn permanent_clone_failures_are_not_retried() {
        assert!(clone_failure_is_permanent(
            "git clone failed: fatal: repository 'https://github.com/o/r.git/' not found"
        ));
        assert!(clone_failure_is_permanent(
            "git clone failed: could not read Username for 'https://github.com': terminal prompts disabled"
        ));
        assert!(!clone_failure_is_permanent(
            "git clone failed: RPC failed; HTTP/2 stream 0 was not closed cleanly"
        ));
        assert!(!clone_failure_is_permanent("clone stalled: no data from GitHub for 120 s. Retry."));
    }

    #[test]
    fn staging_folder_is_hidden_and_inside_the_parent() {
        let p = staging_destination(Path::new("/tmp/dl"), "repo").unwrap();
        assert_eq!(p, Path::new("/tmp/dl/.gitdock-clone-repo"));
        assert!(staging_destination(Path::new("/tmp/dl"), "../x").is_err());
    }

    #[test]
    fn repo_watchers_rejects_bad_names_before_any_request() {
        assert!(repo_watchers("bad owner", "repo", None).is_err());
        assert!(repo_watchers("owner", "../repo", None).is_err());
    }
}
