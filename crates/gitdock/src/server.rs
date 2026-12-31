use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gitdock_core::config::{is_loopback_bind, AppConfig};
use gitdock_core::service::AppState;
use gitdock_core::Error;
use serde::Deserialize;
use serde_json::json;

const MAX_BODY: usize = 256 * 1024;

const INDEX_HTML: &str = include_str!("../../../legacy/index.html");
const APP_CSS: &str = include_str!("../../../legacy/app.css");
const APP_JS: &str = include_str!("../../../legacy/app.js");
const BOOTSTRAP_JS: &str = include_str!("../../../legacy/bootstrap.js");

pub fn run(cfg: AppConfig) -> Result<(), String> {
    let bind = cfg.bind.clone();
    if !is_loopback_bind(&bind) {
        return Err(
            "gitdock serve only binds loopback (127.0.0.1 or [::1]); refusing non-local bind"
                .into(),
        );
    }
    let watch = cfg.watch;
    let state = Arc::new(AppState::load());
    {
        let mut c = state.config.lock().unwrap();
        *c = cfg;
    }

    let listener = TcpListener::bind(&bind).map_err(|e| format!("bind {bind}: {e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    println!("GitDock listening on http://{addr}");
    let _ = gitdock_core::launch::open_url(&format!("http://127.0.0.1:{}", addr.port()));

    if watch {
        #[cfg(feature = "watch")]
        {
            use std::sync::atomic::AtomicBool;
            let running = Arc::new(AtomicBool::new(true));
            let st = Arc::clone(&state);
            let roots = st.config.lock().unwrap().scan_roots_or_default();
            gitdock_core::watch::start_poll_watcher(
                roots,
                Duration::from_millis(800),
                running,
                move || {
                    st.start_scan();
                },
            );
        }
        #[cfg(not(feature = "watch"))]
        {
            eprintln!("gitdock: --watch ignored (build without `watch` feature)");
        }
    }

    state.start_scan();

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let st = Arc::clone(&state);
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, &st) {
                        eprintln!("gitdock: {e}");
                    }
                });
            }
            Err(e) => eprintln!("gitdock: accept {e}"),
        }
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream, state: &Arc<AppState>) -> Result<(), String> {
    stream.set_read_timeout(Some(Duration::from_secs(15))).ok();
    let mut buf = vec![0u8; 16 * 1024];
    let n = stream.read(&mut buf).map_err(|e| e.to_string())?;
    if n == 0 {
        return Ok(());
    }
    buf.truncate(n);
    let header_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .ok_or_else(|| "malformed request".to_string())?;
    let header = std::str::from_utf8(&buf[..header_end]).map_err(|e| e.to_string())?;
    let mut lines = header.split("\r\n");
    let req = lines.next().unwrap_or("");
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    let mut content_length = 0usize;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(v) = lower.strip_prefix("content-length:") {
            content_length = v.trim().parse().unwrap_or(0);
        }
    }
    if content_length > MAX_BODY {
        return write_response(
            &mut stream,
            413,
            "application/json",
            br#"{"error":"request too large"}"#,
        );
    }
    let mut body = buf[header_end..].to_vec();
    while body.len() < content_length {
        let mut more = vec![0u8; content_length - body.len()];
        let k = stream.read(&mut more).map_err(|e| e.to_string())?;
        if k == 0 {
            break;
        }
        more.truncate(k);
        body.extend_from_slice(&more);
    }
    if body.len() > content_length {
        body.truncate(content_length);
    }
    let (status, ctype, payload) = route(method, path, &body, state);
    write_response(&mut stream, status, ctype, &payload)
}

fn route(method: &str, path: &str, body: &[u8], state: &Arc<AppState>) -> (u16, &'static str, Vec<u8>) {
    let (path_only, query) = split_query(path);
    match (method, path_only) {
        ("GET", "/") | ("GET", "/index.html") => {
            (200, "text/html; charset=utf-8", INDEX_HTML.as_bytes().to_vec())
        }
        ("GET", "/app.css") => (200, "text/css; charset=utf-8", APP_CSS.as_bytes().to_vec()),
        ("GET", "/app.js") => (
            200,
            "application/javascript; charset=utf-8",
            APP_JS.as_bytes().to_vec(),
        ),
        ("GET", "/bootstrap.js") => (
            200,
            "application/javascript; charset=utf-8",
            BOOTSTRAP_JS.as_bytes().to_vec(),
        ),
        ("GET", "/health") => json_ok(json!({"ok": true})),
        ("GET", "/api/tools") => {
            let q = query_param(query, "q").unwrap_or_default();
            let filter = query_param(query, "filter").unwrap_or_else(|| "all".into());
            match serde_json::to_vec(&state.list_tools(&q, &filter)) {
                Ok(v) => (200, "application/json", v),
                Err(e) => json_err(500, &e.to_string()),
            }
        }
        ("GET", "/api/status") => match serde_json::to_vec(&state.status()) {
            Ok(v) => (200, "application/json", v),
            Err(e) => json_err(500, &e.to_string()),
        },
        ("GET", "/api/config") => match serde_json::to_vec(&state.get_config()) {
            Ok(v) => (200, "application/json", v),
            Err(e) => json_err(500, &e.to_string()),
        },
        ("PUT", "/api/config") | ("POST", "/api/config") => {
            match serde_json::from_slice::<AppConfig>(body) {
                Ok(cfg) => match state.put_config(cfg) {
                    Ok(()) => json_ok(json!({"ok": true})),
                    Err(e) => json_err(500, e.message()),
                },
                Err(e) => json_err(400, &e.to_string()),
            }
        }
        ("POST", "/api/scan") => {
            state.start_scan();
            json_ok(json!({"ok": true}))
        }
        ("POST", "/api/launch") => map_id(body, |id, extra| {
            map_err(state.launch_id(id, extra.confirm))
        }),
        ("POST", "/api/pin") => map_id(body, |id, _| match state.pin_id(id) {
            Ok(p) => json_ok(json!({"ok": true, "path": p.to_string_lossy()})),
            Err(e) => json_err(500, e.message()),
        }),
        ("POST", "/api/favorite") => map_id(body, |id, extra| match state.set_favorite(id, extra.favorite)
        {
            Ok(fav) => json_ok(json!({"ok": true, "favorite": fav})),
            Err(e) => json_err(404, e.message()),
        }),
        ("POST", "/api/trust") => map_id(body, |id, extra| {
            match state.set_trusted(id, extra.trusted.unwrap_or(true)) {
                Ok(t) => json_ok(json!({"ok": true, "trusted": t})),
                Err(e) => json_err(404, e.message()),
            }
        }),
        ("POST", "/api/forget") => map_id(body, |id, _| map_err(state.forget(id))),
        ("POST", "/api/open-editor") => map_id(body, |id, _| map_err(state.open_editor_id(id))),
        ("POST", "/api/check-updates") => match state.check_updates() {
            Ok(n) => json_ok(json!({"ok": true, "marked": n})),
            Err(e) => json_err(500, e.message()),
        },
        ("POST", "/api/launch-opts") => map_id(body, |id, extra| {
            match state.set_launch_opts(id, extra.working_dir, extra.env_vars.unwrap_or_default()) {
                Ok(()) => json_ok(json!({"ok": true})),
                Err(e) => json_err(404, e.message()),
            }
        }),
        ("POST", "/api/open-folder") => map_id(body, |id, _| map_err(state.open_folder_id(id))),
        ("POST", "/api/open-readme") => map_id(body, |id, _| map_err(state.open_readme_id(id))),
        ("POST", "/api/open-github") => map_id(body, |id, _| map_err(state.open_github_id(id))),
        ("POST", "/api/open-github-page") => match serde_json::from_slice::<GithubPageBody>(body) {
            Ok(p) => map_err(state.open_github_page(&p.owner, &p.repo, p.page.as_deref().unwrap_or("view"))),
            Err(e) => json_err(400, &e.to_string()),
        },
        ("GET", "/api/discover") => {
            let q = query_param(query, "q").unwrap_or_default();
            let category = query_param(query, "category").unwrap_or_else(|| "all".into());
            match state.discover_search(&q, &category) {
                Ok(v) => match serde_json::to_vec(&v) {
                    Ok(b) => (200, "application/json", b),
                    Err(e) => json_err(500, &e.to_string()),
                },
                Err(e) => discover_err(e.message()),
            }
        }
        ("GET", "/api/discover/trending") => {
            let category = query_param(query, "category").unwrap_or_else(|| "all".into());
            match state.discover_trending(&category) {
                Ok(v) => match serde_json::to_vec(&v) {
                    Ok(b) => (200, "application/json", b),
                    Err(e) => json_err(500, &e.to_string()),
                },
                Err(e) => discover_err(e.message()),
            }
        }
        ("GET", "/api/discover/watchers") => {
            let repos: Vec<String> = query_param(query, "repos")
                .unwrap_or_default()
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            match serde_json::to_vec(&state.discover_watchers(&repos)) {
                Ok(v) => (200, "application/json", v),
                Err(e) => json_err(500, &e.to_string()),
            }
        }
        ("GET", "/api/discover/assets") => {
            let owner = query_param(query, "owner").unwrap_or_default();
            let repo = query_param(query, "repo").unwrap_or_default();
            match state.discover_assets(&owner, &repo) {
                Ok(v) => match serde_json::to_vec(&v) {
                    Ok(b) => (200, "application/json", b),
                    Err(e) => json_err(500, &e.to_string()),
                },
                Err(e) => discover_err(e.message()),
            }
        }
        ("POST", "/api/discover/download") => match serde_json::from_slice::<DownloadBody>(body) {
            Ok(d) => match state.start_download(
                d.url,
                d.filename,
                d.owner,
                d.repo,
                d.description,
                d.extract,
            ) {
                Ok(()) => json_ok(json!({"ok": true})),
                Err(e) => json_err(400, e.message()),
            },
            Err(e) => json_err(400, &e.to_string()),
        },
        ("GET", "/api/discover/progress") => match serde_json::to_vec(&state.download_progress()) {
            Ok(v) => (200, "application/json", v),
            Err(e) => json_err(500, &e.to_string()),
        },
        ("POST", "/api/discover/cancel") => {
            state.cancel_download();
            json_ok(json!({"ok": true}))
        }
        ("GET", "/api/discover/icon") => {
            let Some(owner) = query_param(query, "owner") else {
                return json_err(400, "missing owner");
            };
            let url = query_param(query, "url").unwrap_or_default();
            match state.discover_icon(&owner, &url) {
                Ok((bytes, ctype)) => (200, ctype, bytes),
                Err(e) => json_err(404, e.message()),
            }
        }
        ("GET", "/api/icon") => {
            let Some(id) = query_param(query, "id") else {
                return json_err(400, "missing id");
            };
            match state.icon_bytes(&id) {
                Ok((bytes, ctype)) => (200, ctype, bytes),
                Err(e) => json_err(404, e.message()),
            }
        }
        _ => (404, "text/plain; charset=utf-8", b"not found".to_vec()),
    }
}

#[derive(Deserialize)]
struct GithubPageBody {
    owner: String,
    repo: String,
    #[serde(default)]
    page: Option<String>,
}

#[derive(Deserialize)]
struct DownloadBody {
    url: String,
    filename: String,
    owner: String,
    repo: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    extract: bool,
}

fn discover_err(msg: &str) -> (u16, &'static str, Vec<u8>) {
    if msg.to_ascii_lowercase().contains("rate limit") {
        json_err(429, msg)
    } else if msg.contains("enter a search") || msg.contains("invalid") {
        json_err(400, msg)
    } else {
        json_err(500, msg)
    }
}

#[derive(Deserialize)]
struct IdBody {
    id: String,
    #[serde(default)]
    confirm: bool,
    #[serde(default)]
    favorite: Option<bool>,
    #[serde(default)]
    trusted: Option<bool>,
    #[serde(default)]
    working_dir: Option<String>,
    #[serde(default)]
    env_vars: Option<std::collections::BTreeMap<String, String>>,
}

fn map_id(
    body: &[u8],
    f: impl FnOnce(&str, IdBody) -> (u16, &'static str, Vec<u8>),
) -> (u16, &'static str, Vec<u8>) {
    match serde_json::from_slice::<IdBody>(body) {
        Ok(parsed) => f(&parsed.id.clone(), parsed),
        Err(e) => json_err(400, &e.to_string()),
    }
}

fn map_err(res: Result<(), Error>) -> (u16, &'static str, Vec<u8>) {
    match res {
        Ok(()) => json_ok(json!({"ok": true})),
        Err(e) => {
            let msg = e.message().to_string();
            if msg.starts_with("untrusted:") {
                json_err(403, &msg)
            } else if msg == "unknown tool" {
                json_err(404, &msg)
            } else {
                json_err(500, &msg)
            }
        }
    }
}

fn split_query(path: &str) -> (&str, &str) {
    match path.find('?') {
        Some(i) => (&path[..i], &path[i + 1..]),
        None => (path, ""),
    }
}

fn json_ok(v: serde_json::Value) -> (u16, &'static str, Vec<u8>) {
    (200, "application/json", v.to_string().into_bytes())
}

fn json_err(code: u16, msg: &str) -> (u16, &'static str, Vec<u8>) {
    (
        code,
        "application/json",
        json!({"error": msg}).to_string().into_bytes(),
    )
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let mut kv = pair.splitn(2, '=');
        if kv.next() == Some(key) {
            let v = kv.next().unwrap_or("");
            return Some(url_decode(v));
        }
    }
    None
}

fn url_decode(s: &str) -> String {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < b.len() => {
                let hex = &s[i + 1..i + 3];
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    ctype: &str,
    body: &[u8],
) -> Result<(), String> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        429 => "Too Many Requests",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(body).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const IPC_COMMANDS: &[&str] = &[
        "list_tools",
        "get_status",
        "get_config",
        "save_config",
        "scan_now",
        "launch_tool",
        "pin_tool",
        "set_favorite",
        "forget_tool",
        "set_trusted",
        "open_editor",
        "check_updates",
        "set_launch_opts",
        "open_folder",
        "open_readme",
        "open_github",
        "open_github_page",
        "tool_icon",
        "discover_search",
        "discover_trending",
        "discover_watchers",
        "discover_icon",
        "discover_assets",
        "start_download",
        "download_progress",
        "cancel_download",
    ];

    const HTTP_ROUTES: &[&str] = &[
        "/api/tools",
        "/api/status",
        "/api/config",
        "/api/scan",
        "/api/launch",
        "/api/pin",
        "/api/favorite",
        "/api/forget",
        "/api/trust",
        "/api/open-editor",
        "/api/check-updates",
        "/api/launch-opts",
        "/api/open-folder",
        "/api/open-readme",
        "/api/open-github",
        "/api/open-github-page",
        "/api/icon",
        "/api/discover",
        "/api/discover/icon",
        "/api/discover/trending",
        "/api/discover/watchers",
        "/api/discover/assets",
        "/api/discover/download",
        "/api/discover/progress",
        "/api/discover/cancel",
    ];

    #[test]
    fn ipc_http_js_command_parity() {
        let http = include_str!("server.rs");
        let tauri = include_str!("../../../src-tauri/src/lib.rs");
        let js = include_str!("../../../src/lib/ipc.ts");
        let legacy_js = include_str!("../../../legacy/app.js");
        for cmd in IPC_COMMANDS {
            assert!(
                tauri.contains(&format!("fn {cmd}")),
                "tauri missing {cmd}"
            );
            // Each UI needs a browser-mode case for the command, not just a mention of it.
            assert!(
                js.contains(&format!("case \"{cmd}\"")),
                "ipc.ts missing a case for {cmd}"
            );
            assert!(
                legacy_js.contains(&format!("case \"{cmd}\"")),
                "legacy app.js missing a case for {cmd}"
            );
        }
        for route in HTTP_ROUTES {
            assert!(http.contains(&format!("\"{route}\"")), "http missing {route}");
        }
        assert!(
            http.contains("Connection: close\\r\\n\\r\\n"),
            "response headers must close without extra origin header"
        );
        assert!(http.contains("MAX_BODY"));
        assert!(js.contains("extract: !!args.extract") || js.contains("extract: !!args.extract"));
        assert!(legacy_js.contains("extract: !!args.extract"));
        assert!(tauri.contains("extract: Option<bool>"));
        assert!(INDEX_HTML.contains("src=\"bootstrap.js\""));
        assert!(INDEX_HTML.contains("src=\"app.js\""));
        assert!(!INDEX_HTML.contains("?v="));
        assert!(INDEX_HTML.contains("href=\"#settingsView\""));
        assert!(INDEX_HTML.contains("href=\"#discover\""));
        assert!(!INDEX_HTML.contains("<script>\n"));
        assert!(APP_CSS.contains("#settingsView:target"));
        assert!(!APP_JS.contains("??"));
        assert!(!APP_JS.contains("catch {"));
        assert!(!BOOTSTRAP_JS.contains("??"));
        assert!(!BOOTSTRAP_JS.contains("catch {"));
        assert!(http.contains("\"/bootstrap.js\""));
    }

    #[test]
    fn download_body_fields() {
        let raw = r#"{"url":"https://github.com/a/b/releases/download/v1/x","filename":"x","owner":"a","repo":"b"}"#;
        let d: DownloadBody = serde_json::from_str(raw).unwrap();
        assert_eq!(d.owner, "a");
        assert!(!d.extract);
    }
}
