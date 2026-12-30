use std::fs;
use std::path::Path;

use crate::scan::MAX_METADATA_BYTES;

fn trim_github_token(s: &str) -> &str {
    s.trim_matches(|c: char| {
        matches!(
            c,
            '"' | '\'' | '`' | ',' | ';' | ')' | '(' | ']' | '[' | '}' | '{' | '<' | '>' | '\\'
        )
    })
}

/// Parse `github.com[:/]owner/repo` out of a remote or page URL.
pub fn parse_github_remote(url: &str) -> Option<(String, String)> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let idx = lower.find("github.com")?;
    let after = &trimmed[idx + "github.com".len()..];
    let after = after.trim_start_matches(':').trim_start_matches('/');
    let mut parts = after.split(['/', '?', '#']);
    let owner = trim_github_token(parts.next()?.trim());
    let repo_raw = trim_github_token(parts.next()?.trim());
    if owner.is_empty() || repo_raw.is_empty() {
        return None;
    }
    let repo = trim_github_token(repo_raw.trim_end_matches(".git"));
    if !valid_github_component(owner) || !valid_github_component(repo) {
        return None;
    }
    Some((owner.to_string(), repo.to_string()))
}

/// Canonical `https://github.com/owner/repo` (no `.git`, no SSH form).
pub fn normalize_github_url(url: &str) -> Option<String> {
    let (owner, repo) = parse_github_remote(url)?;
    Some(format!("https://github.com/{owner}/{repo}"))
}

/// `view` | `fork` | `readme` — github.com only.
pub fn github_page_url(owner: &str, repo: &str, page: &str) -> Option<String> {
    if !valid_github_component(owner) || !valid_github_component(repo) {
        return None;
    }
    Some(match page {
        "fork" => format!("https://github.com/{owner}/{repo}/fork"),
        "readme" => format!("https://github.com/{owner}/{repo}#readme"),
        _ => format!("https://github.com/{owner}/{repo}"),
    })
}

pub fn valid_github_component(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        && s != "."
        && s != ".."
}

/// Return every distinct (owner, repo) mentioned in free text.
pub fn find_github_in_text(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut start = 0;
    while let Some(idx) = lower[start..].find("github.com") {
        let abs = start + idx;
        let slice = &text[abs..];
        if let Some(pair) = parse_github_remote(slice) {
            if !out.contains(&pair) {
                out.push(pair);
            }
        }
        start = abs + 10;
        if start >= text.len() {
            break;
        }
    }
    out
}

pub fn origin_url_from_git_config(text: &str) -> Option<String> {
    let mut section = String::new();
    let mut subsection: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let inner = line[1..line.len() - 1].trim();
            if let Some(sp) = inner.find(char::is_whitespace) {
                section = inner[..sp].trim().to_ascii_lowercase();
                let rest = inner[sp + 1..].trim().trim_matches('"').trim_matches('\'');
                subsection = Some(rest.to_string());
            } else {
                section = inner.to_ascii_lowercase();
                subsection = None;
            }
            continue;
        }
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().to_ascii_lowercase();
            let value = unquote(line[eq + 1..].trim());
            if section == "remote" && subsection.as_deref() == Some("origin") && key == "url" {
                return Some(value);
            }
        }
    }
    None
}

fn unquote(s: &str) -> String {
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

/// Read `.git/config` without walking `.git/objects`. Follows a one-level `gitdir:` pointer.
pub fn read_origin_from_git_dir(dir: &Path) -> Option<String> {
    let git = dir.join(".git");
    if git.is_file() {
        let text = read_capped(&git)?;
        if let Some(rest) = text.lines().find_map(|l| {
            let l = l.trim();
            l.strip_prefix("gitdir:").map(str::trim)
        }) {
            let gitdir = if Path::new(rest).is_absolute() {
                Path::new(rest).to_path_buf()
            } else {
                dir.join(rest)
            };
            let cfg = gitdir.join("config");
            let cfg_text = read_capped(&cfg)?;
            return origin_url_from_git_config(&cfg_text);
        }
        return None;
    }
    if git.is_dir() {
        let cfg = git.join("config");
        let cfg_text = read_capped(&cfg)?;
        return origin_url_from_git_config(&cfg_text);
    }
    None
}

fn read_capped(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_METADATA_BYTES {
        return None;
    }
    fs::read_to_string(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_https_and_ssh() {
        assert_eq!(
            parse_github_remote("https://github.com/acme/tools.git"),
            Some(("acme".into(), "tools".into()))
        );
        assert_eq!(
            parse_github_remote("git@github.com:acme/tools.git"),
            Some(("acme".into(), "tools".into()))
        );
        assert_eq!(
            parse_github_remote("ssh://git@github.com/acme/tools"),
            Some(("acme".into(), "tools".into()))
        );
        assert_eq!(
            normalize_github_url("git@github.com:acme/tools.git").as_deref(),
            Some("https://github.com/acme/tools")
        );
        assert_eq!(
            normalize_github_url("https://github.com/acme/tools.git").as_deref(),
            Some("https://github.com/acme/tools")
        );
        assert_eq!(
            github_page_url("acme", "tools", "fork").as_deref(),
            Some("https://github.com/acme/tools/fork")
        );
        assert_eq!(github_page_url("../x", "tools", "view"), None);
        assert_eq!(
            parse_github_remote("git+ssh://git@github.com/acme/tools.git"),
            Some(("acme".into(), "tools".into()))
        );
        assert_eq!(
            parse_github_remote("git+https://github.com/acme/tools.git"),
            Some(("acme".into(), "tools".into()))
        );
        assert_eq!(parse_github_remote("https://gitlab.com/acme/tools"), None);
        assert_eq!(
            parse_github_remote(r#""https://github.com/acme/tools.git""#),
            Some(("acme".into(), "tools".into()))
        );
    }

    #[test]
    fn parses_manifest_repository_fields() {
        let cargo = r#"
[package]
repository = "https://github.com/acme/tools.git"
"#;
        assert_eq!(
            find_github_in_text(cargo),
            vec![("acme".to_string(), "tools".to_string())]
        );
        let pkg = r#"{"repository":"git@github.com:acme/tools.git"}"#;
        assert_eq!(
            find_github_in_text(pkg),
            vec![("acme".to_string(), "tools".to_string())]
        );
        let gomod = "module example.com/x\n// https://github.com/acme/tools\n";
        assert_eq!(
            find_github_in_text(gomod),
            vec![("acme".to_string(), "tools".to_string())]
        );
    }

    #[test]
    fn origin_parser_reads_remote() {
        let cfg = r#"
[core]
    repositoryformatversion = 0
[remote "origin"]
    url = https://github.com/octo/cat.git
    fetch = +refs/heads/*:refs/remotes/origin/*
"#;
        assert_eq!(
            origin_url_from_git_config(cfg).as_deref(),
            Some("https://github.com/octo/cat.git")
        );
    }

    #[test]
    fn finds_url_in_readme() {
        let text = "See https://github.com/foo/bar for docs.\nAlso git@github.com:foo/bar.git";
        let found = find_github_in_text(text);
        assert_eq!(found, vec![("foo".to_string(), "bar".to_string())]);
    }
}
