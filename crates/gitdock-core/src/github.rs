use std::process::Command;

use serde::Deserialize;

use crate::error::{Error, Result};

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubRepoMeta {
    pub description: Option<String>,
    pub html_url: Option<String>,
    pub pushed_at: Option<String>,
    pub stargazers_count: Option<u64>,
    pub owner: Option<GitHubOwner>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubOwner {
    pub login: Option<String>,
    pub avatar_url: Option<String>,
}

/// Fetch public repo metadata. Opt-in only. Never sends local paths or file contents.
pub fn fetch_repo_meta(owner: &str, repo: &str) -> Result<GitHubRepoMeta> {
    if !crate::git::valid_github_component(owner) || !crate::git::valid_github_component(repo) {
        return Err(Error::new("invalid GitHub owner/repo"));
    }
    let url = format!("https://api.github.com/repos/{owner}/{repo}");
    // Prefer curl so we do not vendor a TLS stack. No local paths in the request.
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: GitDock",
            "--max-time",
            "8",
            &url,
        ])
        .output()
        .map_err(|e| Error::new(format!("curl not available: {e}")))?;
    if !output.status.success() {
        return Err(Error::new(format!(
            "GitHub metadata request failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let meta: GitHubRepoMeta = serde_json::from_slice(&output.stdout)?;
    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_names() {
        assert!(fetch_repo_meta("../etc", "passwd").is_err());
        assert!(fetch_repo_meta("ok", "has space").is_err());
    }
}
