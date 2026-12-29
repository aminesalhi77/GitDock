use std::process::Command;

use serde::Deserialize;

use crate::error::{Error, Result};

/// HTTP GET to api.github.com. Never logs the token. Never sends local paths.
pub fn github_get(url: &str, token: Option<&str>) -> Result<String> {
    if !url.starts_with("https://api.github.com/") {
        return Err(Error::new("refusing non-GitHub API URL"));
    }
    let mut args = vec![
        "-sS".into(),
        "-L".into(),
        "-H".into(),
        "Accept: application/vnd.github+json".into(),
        "-H".into(),
        "User-Agent: GitDock".into(),
        "--max-time".into(),
        "12".into(),
        "-w".into(),
        "\nGITDOCK_HTTP:%{http_code}".into(),
    ];
    if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
        args.push("-H".into());
        args.push(format!("Authorization: Bearer {t}"));
    }
    args.push(url.into());
    let output = Command::new("curl")
        .args(&args)
        .output()
        .map_err(|e| Error::new(format!("curl not available: {e}")))?;
    let combined = String::from_utf8_lossy(&output.stdout);
    let (body, code) = match combined.rfind("GITDOCK_HTTP:") {
        Some(i) => (
            combined[..i].trim_end().to_string(),
            combined[i + "GITDOCK_HTTP:".len()..].trim().to_string(),
        ),
        None => (combined.to_string(), "000".into()),
    };
    if code == "403" || code == "429" || body.to_ascii_lowercase().contains("rate limit") {
        return Err(Error::new(
            "GitHub API rate limit exceeded. Add an optional token in Settings or wait and retry.",
        ));
    }
    if code == "404" {
        return Err(Error::new("404"));
    }
    if code != "200" {
        let msg = crate::error::redact_secret(
            &format!("GitHub request failed ({code})"),
            token.unwrap_or(""),
        );
        return Err(Error::new(msg));
    }
    Ok(body)
}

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
    let body = github_get(&url, None)?;
    let meta: GitHubRepoMeta = serde_json::from_str(&body)?;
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

    #[test]
    fn github_get_rejects_non_api() {
        assert!(github_get("https://evil.example/x", None).is_err());
        assert!(github_get("http://api.github.com/repos/a/b", None).is_err());
    }
}
