use std::process::Command;

use serde::Deserialize;

use crate::error::{Error, Result};

struct CurlBody {
    body: String,
    code: String,
    stderr: String,
}

fn curl_program() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn looks_like_json(s: &str) -> bool {
    let t = s.trim();
    (t.starts_with('{') && t.ends_with('}')) || (t.starts_with('[') && t.ends_with(']'))
}

fn github_error_json(body: &str) -> bool {
    let t = body.to_ascii_lowercase();
    t.contains("documentation_url") && t.contains("\"message\"") && !t.contains("\"items\"")
}

fn split_curl_body(stdout: &str) -> (String, String) {
    match stdout.rfind("GITDOCK_HTTP:") {
        Some(i) => (
            stdout[..i].trim_end().to_string(),
            stdout[i + "GITDOCK_HTTP:".len()..].trim().to_string(),
        ),
        None => (stdout.trim_end().to_string(), "000".into()),
    }
}

fn retryable(code: &str) -> bool {
    matches!(code, "" | "000" | "502" | "503" | "504")
}

fn friendly_network_error(stderr: &str) -> String {
    let e = stderr.to_ascii_lowercase();
    if e.contains("(6)") || e.contains("could not resolve") || e.contains("not resolve host") {
        return "Can't reach GitHub (DNS). Check your network and retry.".into();
    }
    if e.contains("(28)") || e.contains("timed out") || e.contains("timeout") {
        return "GitHub timed out. Check your network or add a token in Settings.".into();
    }
    if e.contains("(35)")
        || e.contains("(60)")
        || e.contains("ssl")
        || e.contains("certificate")
        || e.contains("tls")
    {
        return "GitHub TLS failed. Check proxy or certificates.".into();
    }
    if e.contains("(7)") || e.contains("failed to connect") || e.contains("couldn't connect") {
        return "Can't connect to GitHub. Check your network or proxy.".into();
    }
    if e.contains("(56)") || e.contains("connection reset") || e.contains("empty reply") {
        return "GitHub closed the connection. Retry, or add a token in Settings.".into();
    }
    "Can't reach GitHub. Check your network, then retry. A token in Settings can help.".into()
}

fn fail_message(code: &str, stderr: &str, token: Option<&str>) -> Error {
    let raw = if code == "000" || code.is_empty() {
        friendly_network_error(stderr)
    } else {
        format!("GitHub request failed ({code})")
    };
    Error::new(crate::error::redact_secret(&raw, token.unwrap_or("")))
}

fn rate_limit_err() -> Error {
    Error::new(
        "GitHub API rate limit exceeded. Add an optional token in Settings or wait and retry.",
    )
}

fn curl_github(url: &str, token: Option<&str>, extra: &[&str]) -> Result<CurlBody> {
    let mut args: Vec<String> = vec![
        "-sS".into(),
        "-L".into(),
        "--globoff".into(),
        "--http1.1".into(),
        "-A".into(),
        "GitDock/0.2".into(),
        "-H".into(),
        "Accept: application/vnd.github+json".into(),
        "-H".into(),
        "X-GitHub-Api-Version: 2022-11-28".into(),
        "--connect-timeout".into(),
        "10".into(),
        "--max-time".into(),
        "15".into(),
        "-w".into(),
        "\nGITDOCK_HTTP:%{http_code}".into(),
    ];
    args.extend(extra.iter().map(|s| (*s).to_string()));
    if let Some(t) = token.map(str::trim).filter(|s| !s.is_empty()) {
        args.push("-H".into());
        args.push(format!("Authorization: Bearer {t}"));
    }
    args.push(url.into());
    let output = match Command::new(curl_program()).args(&args).output() {
        Ok(o) => o,
        Err(e) if cfg!(windows) => Command::new("curl")
            .args(&args)
            .output()
            .map_err(|e2| Error::new(format!("curl not available: {e}; {e2}")))?,
        Err(e) => return Err(Error::new(format!("curl not available: {e}"))),
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let (body, code) = split_curl_body(&stdout);
    Ok(CurlBody {
        body,
        code,
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// HTTP GET to api.github.com. Never logs the token. Never sends local paths.
pub fn github_get(url: &str, token: Option<&str>) -> Result<String> {
    if !url.starts_with("https://api.github.com/") {
        return Err(Error::new("refusing non-GitHub API URL"));
    }
    // HTTP/2 and IPv6 timeouts are the usual source of curl http_code 000.
    let attempts: &[&[&str]] = &[&[], &["--ipv4"]];
    let mut last: Option<CurlBody> = None;
    for extra in attempts {
        let got = curl_github(url, token, extra)?;
        let lower = got.body.to_ascii_lowercase();
        if got.code == "403" || got.code == "429" || lower.contains("rate limit") {
            return Err(rate_limit_err());
        }
        if got.code == "404" {
            return Err(Error::new("404"));
        }
        if got.code == "200" {
            return Ok(got.body);
        }
        if looks_like_json(&got.body) && !github_error_json(&got.body) && retryable(&got.code) {
            return Ok(got.body);
        }
        if !retryable(&got.code) {
            return Err(fail_message(&got.code, &got.stderr, token));
        }
        last = Some(got);
    }
    let got = last.unwrap_or(CurlBody {
        body: String::new(),
        code: "000".into(),
        stderr: String::new(),
    });
    Err(fail_message(&got.code, &got.stderr, token))
}

const AVATAR_MAX: usize = 256 * 1024;

/// GitHub user/org avatars only. The webview never loads GitHub; core fetches bytes.
pub fn is_avatar_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("https://avatars.githubusercontent.com/")
        && u.len() <= 240
        && !u.contains("..")
        && !u.contains('\\')
        && !u.contains(' ')
        && u.chars().all(|c| c.is_ascii() && !c.is_ascii_control())
}

fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF8") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    None
}

fn split_curl_bytes(stdout: &[u8]) -> (Vec<u8>, String) {
    const MARK: &[u8] = b"GITDOCK_HTTP:";
    match stdout.windows(MARK.len()).rposition(|w| w == MARK) {
        Some(i) => {
            let mut body = stdout[..i].to_vec();
            if body.last() == Some(&b'\n') {
                body.pop();
            }
            if body.last() == Some(&b'\r') {
                body.pop();
            }
            let code = String::from_utf8_lossy(&stdout[i + MARK.len()..])
                .trim()
                .to_string();
            (body, code)
        }
        None => (stdout.to_vec(), "000".into()),
    }
}

/// Download a GitHub avatar. Never follows off avatars.githubusercontent.com.
pub fn fetch_avatar(url: &str) -> Result<(Vec<u8>, &'static str)> {
    if !is_avatar_url(url) {
        return Err(Error::new("refusing non-avatar URL"));
    }
    let output = match Command::new(curl_program())
        .args([
            "-sS",
            "-L",
            "--globoff",
            "--http1.1",
            "-A",
            "GitDock/0.2",
            "-H",
            "Accept: image/*",
            "--connect-timeout",
            "6",
            "--max-time",
            "12",
            "--max-filesize",
            "262144",
            "--max-redirs",
            "3",
            "--proto-redir",
            "=https",
            "-w",
            "\nGITDOCK_HTTP:%{http_code}",
            url,
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => return Err(Error::new(format!("curl not available: {e}"))),
    };
    let (body, code) = split_curl_bytes(&output.stdout);
    if code == "403" || code == "429" {
        return Err(rate_limit_err());
    }
    if code != "200" {
        return Err(Error::new("avatar download failed"));
    }
    if body.len() > AVATAR_MAX {
        return Err(Error::new("avatar too large"));
    }
    let ctype = sniff_image(&body).ok_or_else(|| Error::new("avatar was not an image"))?;
    Ok((body, ctype))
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

    #[test]
    fn split_curl_body_reads_write_out() {
        let (body, code) = split_curl_body("{\"ok\":true}\nGITDOCK_HTTP:200");
        assert_eq!(body, "{\"ok\":true}");
        assert_eq!(code, "200");
        let (empty, zero) = split_curl_body("");
        assert!(empty.is_empty());
        assert_eq!(zero, "000");
    }

    #[test]
    fn friendly_zero_does_not_say_000() {
        let dns = friendly_network_error("curl: (6) Could not resolve host: api.github.com");
        assert!(!dns.contains("000"));
        assert!(dns.to_ascii_lowercase().contains("dns"));
        let generic = friendly_network_error("");
        assert!(!generic.contains("000"));
        assert!(generic.to_ascii_lowercase().contains("github"));
    }

    #[test]
    fn json_detection() {
        assert!(looks_like_json(" {\"items\":[]} "));
        assert!(!github_error_json("{\"items\":[]}"));
        assert!(github_error_json(
            "{\"message\":\"Bad credentials\",\"documentation_url\":\"https://docs.github.com\"}"
        ));
    }

    #[test]
    fn avatar_url_allowlist() {
        assert!(is_avatar_url("https://avatars.githubusercontent.com/u/1?v=4"));
        assert!(!is_avatar_url("https://evil.example/x.png"));
        assert!(!is_avatar_url("https://api.github.com/repos/a/b"));
        assert!(!is_avatar_url("https://avatars.githubusercontent.com/../u/1"));
        assert!(!is_avatar_url("http://avatars.githubusercontent.com/u/1"));
        assert!(fetch_avatar("https://evil.example/x.png").is_err());
    }

    #[test]
    fn sniff_png_jpeg() {
        assert_eq!(sniff_image(&[0x89, b'P', b'N', b'G']), Some("image/png"));
        assert_eq!(sniff_image(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff_image(b"<html>"), None);
        let (body, code) = split_curl_bytes(b"\x89PNG\nGITDOCK_HTTP:200");
        assert_eq!(code, "200");
        assert_eq!(body, b"\x89PNG");
    }
}
