use std::collections::HashMap;
use std::fs;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths::gitdock_data_dir;
use crate::time::now_unix;

const CACHE_TTL_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRepoMeta {
    pub description: Option<String>,
    pub html_url: Option<String>,
    pub pushed_at: Option<String>,
    pub stargazers_count: Option<u64>,
    pub owner: Option<GitHubOwner>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubOwner {
    pub login: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubRelease {
    tag_name: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GithubCache {
    #[serde(default)]
    pub entries: HashMap<String, CachedRepo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CachedRepo {
    pub description: Option<String>,
    pub html_url: Option<String>,
    pub stars: Option<u64>,
    pub latest_release: Option<String>,
    pub fetched_unix: u64,
    pub error: Option<String>,
}

impl GithubCache {
    pub fn path() -> std::path::PathBuf {
        gitdock_data_dir().join("github-meta.json")
    }

    pub fn load() -> Self {
        let path = Self::path();
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn get_fresh(&self, key: &str) -> Option<&CachedRepo> {
        let e = self.entries.get(key)?;
        if now_unix().saturating_sub(e.fetched_unix) < CACHE_TTL_SECS && e.error.is_none() {
            Some(e)
        } else {
            None
        }
    }
}

fn cache_key(owner: &str, repo: &str) -> String {
    format!("{owner}/{repo}")
}

/// Fetch public repo metadata. Opt-in only. Never sends local paths or file contents.
pub fn fetch_repo_meta(owner: &str, repo: &str) -> Result<GitHubRepoMeta> {
    if !crate::git::valid_github_component(owner) || !crate::git::valid_github_component(repo) {
        return Err(Error::new("invalid GitHub owner/repo"));
    }
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    let body = github_get(&url)?;
    let meta: GitHubRepoMeta = serde_json::from_str(&body)?;
    if meta
        .message
        .as_deref()
        .is_some_and(|m| m.to_ascii_lowercase().contains("rate limit"))
    {
        return Err(Error::new("GitHub API rate limit exceeded"));
    }
    Ok(meta)
}

pub fn fetch_latest_release(owner: &str, repo: &str) -> Result<Option<String>> {
    if !crate::git::valid_github_component(owner) || !crate::git::valid_github_component(repo) {
        return Err(Error::new("invalid GitHub owner/repo"));
    }
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/latest");
    match github_get(&url) {
        Ok(body) => {
            let rel: GitHubRelease = serde_json::from_str(&body).unwrap_or(GitHubRelease {
                tag_name: None,
                message: None,
            });
            if rel
                .message
                .as_deref()
                .is_some_and(|m| m.to_ascii_lowercase().contains("rate limit"))
            {
                return Err(Error::new("GitHub API rate limit exceeded"));
            }
            Ok(rel.tag_name)
        }
        Err(e) if e.message().contains("404") => Ok(None),
        Err(e) => Err(e),
    }
}

/// Network fetch + cache write. Returns rate-limit error so callers can stop a batch.
pub fn refresh_repo(owner: &str, repo: &str, cache: &mut GithubCache) -> Result<CachedRepo> {
    let key = cache_key(owner, repo);
    let meta = fetch_repo_meta(owner, repo)?;
    let release = match fetch_latest_release(owner, repo) {
        Ok(t) => t,
        Err(e) if e.message().contains("rate limit") => return Err(e),
        Err(_) => None,
    };
    let entry = CachedRepo {
        description: meta.description,
        html_url: meta.html_url,
        stars: meta.stargazers_count,
        latest_release: release,
        fetched_unix: now_unix(),
        error: None,
    };
    cache.entries.insert(key, entry.clone());
    Ok(entry)
}

fn github_get(url: &str) -> Result<String> {
    let output = Command::new("curl")
        .args([
            "-sS",
            "-L",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: GitDock",
            "--max-time",
            "8",
            "-w",
            "\nGITDOCK_HTTP:%{http_code}",
            url,
        ])
        .output()
        .map_err(|e| Error::new(format!("curl not available: {e}")))?;
    let combined = String::from_utf8_lossy(&output.stdout);
    let (body, code) = match combined.rfind("GITDOCK_HTTP:") {
        Some(i) => {
            let code = combined[i + "GITDOCK_HTTP:".len()..].trim().to_string();
            (combined[..i].trim_end().to_string(), code)
        }
        None => (
            combined.to_string(),
            if output.status.success() {
                "200".into()
            } else {
                "000".into()
            },
        ),
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    if code == "403" || code == "429" || body.to_ascii_lowercase().contains("rate limit") {
        return Err(Error::new("GitHub API rate limit exceeded"));
    }
    if code == "404" {
        return Err(Error::new("404"));
    }
    if code != "200" && !output.status.success() {
        return Err(Error::new(format!(
            "GitHub metadata request failed ({code}): {}",
            stderr.trim()
        )));
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_names() {
        assert!(fetch_repo_meta("../etc", "passwd").is_err());
        assert!(fetch_repo_meta("ok", "has space").is_err());
        assert!(fetch_latest_release("ok", "has space").is_err());
    }

    #[test]
    fn cache_freshness() {
        let mut c = GithubCache::default();
        c.entries.insert(
            "acme/hello".into(),
            CachedRepo {
                description: Some("hi".into()),
                fetched_unix: now_unix(),
                ..CachedRepo::default()
            },
        );
        assert!(c.get_fresh("acme/hello").is_some());
        c.entries.get_mut("acme/hello").unwrap().fetched_unix = 1;
        assert!(c.get_fresh("acme/hello").is_none());
    }
}
