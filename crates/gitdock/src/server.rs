use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use gitdock_core::config::AppConfig;
use gitdock_core::desktop::create_desktop_icon;
use gitdock_core::github::fetch_repo_meta;
use gitdock_core::index::ToolIndex;
use gitdock_core::launch::{launch, open_folder, open_readme_or_github, open_url};
use gitdock_core::scan::{scan, ScanOptions};
use gitdock_core::Tool;
use serde::Deserialize;
use serde_json::json;

const INDEX_HTML: &str = include_str!("../ui/index.html");
const APP_CSS: &str = include_str!("../ui/app.css");
const APP_JS: &str = include_str!("../ui/app.js");

struct State {
    config: Mutex<AppConfig>,
    index: Mutex<ToolIndex>,
    scan: Mutex<ScanStatus>,
    scanning: Mutex<bool>,
}

#[derive(Clone)]
struct ScanStatus {
    status: String,
    message: String,
    found: usize,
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

pub fn run(cfg: AppConfig) -> Result<(), String> {
    let bind = cfg.bind.clone();
    let watch = cfg.watch;
    let idx = ToolIndex::load().unwrap_or_default();
    let state = Arc::new(State {
        config: Mutex::new(cfg),
        index: Mutex::new(idx),
        scan: Mutex::new(ScanStatus::default()),
        scanning: Mutex::new(false),
    });

    let listener = TcpListener::bind(&bind).map_err(|e| format!("bind {bind}: {e}"))?;
    listener
        .set_nonblocking(false)
        .map_err(|e| e.to_string())?;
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
                    kick_scan(&st);
                },
            );
        }
        #[cfg(not(feature = "watch"))]
        {
            eprintln!("gitdock: --watch ignored (build without `watch` feature)");
        }
    }

    // Initial scan in the background so the UI has something to show.
    {
        let st = Arc::clone(&state);
        thread::spawn(move || kick_scan(&st));
    }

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

fn kick_scan(state: &Arc<State>) {
    {
        let mut flag = state.scanning.lock().unwrap();
        if *flag {
            return;
        }
        *flag = true;
    }
    {
        let mut s = state.scan.lock().unwrap();
        s.status = "scanning".into();
        s.message = "Scanning…".into();
    }
    let (roots, include, github_meta) = {
        let cfg = state.config.lock().unwrap();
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
        let mut idx = state.index.lock().unwrap();
        idx.upsert_scanned(tools);
        idx.prune_missing();
        if let Err(e) = idx.save() {
            let mut s = state.scan.lock().unwrap();
            s.status = "error".into();
            s.message = format!("scan save failed: {e}");
            *state.scanning.lock().unwrap() = false;
            return;
        }
    }
    {
        let mut s = state.scan.lock().unwrap();
        s.status = "done".into();
        s.message = format!("Found {found} tools");
        s.found = found;
    }
    *state.scanning.lock().unwrap() = false;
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

fn handle_client(mut stream: TcpStream, state: &Arc<State>) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .ok();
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

fn route(method: &str, path: &str, body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let (path_only, query) = split_query(path);
    match (method, path_only) {
        ("GET", "/") | ("GET", "/index.html") => (200, "text/html; charset=utf-8", INDEX_HTML.as_bytes().to_vec()),
        ("GET", "/app.css") => (200, "text/css; charset=utf-8", APP_CSS.as_bytes().to_vec()),
        ("GET", "/app.js") => (200, "application/javascript; charset=utf-8", APP_JS.as_bytes().to_vec()),
        ("GET", "/health") => json_ok(json!({"ok": true})),
        ("GET", "/api/tools") => api_tools(query, state),
        ("GET", "/api/status") => {
            let s = state.scan.lock().unwrap().clone();
            json_ok(json!({"status": s.status, "message": s.message, "found": s.found}))
        }
        ("GET", "/api/config") => {
            let cfg = state.config.lock().unwrap().clone();
            match serde_json::to_vec(&cfg) {
                Ok(v) => (200, "application/json", v),
                Err(e) => json_err(500, &e.to_string()),
            }
        }
        ("PUT", "/api/config") | ("POST", "/api/config") => api_put_config(body, state),
        ("POST", "/api/scan") => {
            let st = Arc::clone(state);
            thread::spawn(move || kick_scan(&st));
            json_ok(json!({"ok": true}))
        }
        ("POST", "/api/launch") => api_launch(body, state),
        ("POST", "/api/pin") => api_pin(body, state),
        ("POST", "/api/favorite") => api_favorite(body, state),
        ("POST", "/api/trust") => api_trust(body, state),
        ("POST", "/api/forget") => api_forget(body, state),
        ("POST", "/api/open-folder") => api_open(body, state, OpenKind::Folder),
        ("POST", "/api/open-readme") => api_open(body, state, OpenKind::Readme),
        ("POST", "/api/open-github") => api_open(body, state, OpenKind::GitHub),
        ("GET", "/api/icon") => api_icon(query, state),
        _ => (404, "text/plain; charset=utf-8", b"not found".to_vec()),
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

fn api_tools(query: &str, state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let q = query_param(query, "q").unwrap_or_default();
    let filter = query_param(query, "filter").unwrap_or_else(|| "all".into());
    let idx = state.index.lock().unwrap();
    let mut tools: Vec<&Tool> = idx.tools.iter().collect();
    tools.retain(|t| match filter.as_str() {
        "favorites" => t.favorite,
        "cli" => t.launch_mode == gitdock_core::LaunchMode::Terminal,
        "gui" => t.launch_mode == gitdock_core::LaunchMode::Gui,
        "appimages" => t.kind == gitdock_core::ToolKind::Appimage,
        "repos" => t.kind == gitdock_core::ToolKind::Repo,
        "untrusted" => !t.trusted,
        "needs-update" => t.tags.iter().any(|x| x == "needs-update"),
        _ => true,
    });
    if !q.is_empty() {
        let ql = q.to_ascii_lowercase();
        tools.retain(|t| fuzzy_match(&t.name, &ql) || fuzzy_match(&t.path, &ql) || t.tags.iter().any(|tag| fuzzy_match(tag, &ql)));
    }
    match serde_json::to_vec(&tools) {
        Ok(v) => (200, "application/json", v),
        Err(e) => json_err(500, &e.to_string()),
    }
}

fn fuzzy_match(hay: &str, needle: &str) -> bool {
    let h = hay.to_ascii_lowercase();
    if h.contains(needle) {
        return true;
    }
    // subsequence match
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

#[derive(Deserialize)]
struct IdBody {
    id: String,
    #[serde(default)]
    confirm: bool,
    #[serde(default)]
    favorite: Option<bool>,
    #[serde(default)]
    trusted: Option<bool>,
}

fn parse_id(body: &[u8]) -> Result<IdBody, String> {
    serde_json::from_slice(body).map_err(|e| e.to_string())
}

fn api_launch(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let idx = state.index.lock().unwrap();
    let Some(tool) = idx.get(&parsed.id).cloned() else {
        return json_err(404, "unknown tool");
    };
    drop(idx);
    match launch(&tool, parsed.confirm) {
        Ok(_) => {
            if !tool.trusted && parsed.confirm {
                let mut idx = state.index.lock().unwrap();
                idx.set_trusted(&parsed.id, true);
                let _ = idx.save();
            }
            json_ok(json!({"ok": true}))
        }
        Err(e) => {
            let msg = e.message().to_string();
            if msg.starts_with("untrusted:") {
                json_err(403, &msg)
            } else {
                json_err(500, &msg)
            }
        }
    }
}

fn api_pin(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let idx = state.index.lock().unwrap();
    let Some(tool) = idx.get(&parsed.id).cloned() else {
        return json_err(404, "unknown tool");
    };
    drop(idx);
    match create_desktop_icon(&tool, true) {
        Ok(p) => json_ok(json!({"ok": true, "path": p.to_string_lossy()})),
        Err(e) => json_err(500, e.message()),
    }
}

fn api_favorite(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let mut idx = state.index.lock().unwrap();
    let next = parsed.favorite.unwrap_or_else(|| {
        idx.get(&parsed.id)
            .map(|t| !t.favorite)
            .unwrap_or(true)
    });
    if idx.set_favorite(&parsed.id, next) {
        let _ = idx.save();
        json_ok(json!({"ok": true, "favorite": next}))
    } else {
        json_err(404, "unknown tool")
    }
}

fn api_trust(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let mut idx = state.index.lock().unwrap();
    let next = parsed.trusted.unwrap_or(true);
    if idx.set_trusted(&parsed.id, next) {
        let _ = idx.save();
        json_ok(json!({"ok": true, "trusted": next}))
    } else {
        json_err(404, "unknown tool")
    }
}

fn api_forget(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let mut idx = state.index.lock().unwrap();
    if idx.forget(&parsed.id) {
        let _ = idx.save();
        json_ok(json!({"ok": true}))
    } else {
        json_err(404, "unknown tool")
    }
}

enum OpenKind {
    Folder,
    Readme,
    GitHub,
}

fn api_open(body: &[u8], state: &Arc<State>, kind: OpenKind) -> (u16, &'static str, Vec<u8>) {
    let parsed = match parse_id(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e),
    };
    let idx = state.index.lock().unwrap();
    let Some(tool) = idx.get(&parsed.id).cloned() else {
        return json_err(404, "unknown tool");
    };
    drop(idx);
    let res = match kind {
        OpenKind::Folder => open_folder(&tool),
        OpenKind::Readme => open_readme_or_github(&tool).map(|_| ()),
        OpenKind::GitHub => match tool.github_url() {
            Some(u) => open_url(&u),
            None => Err(gitdock_core::Error::new("no GitHub URL")),
        },
    };
    match res {
        Ok(()) => json_ok(json!({"ok": true})),
        Err(e) => json_err(500, e.message()),
    }
}

fn api_put_config(body: &[u8], state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let incoming: AppConfig = match serde_json::from_slice(body) {
        Ok(v) => v,
        Err(e) => return json_err(400, &e.to_string()),
    };
    {
        let mut cfg = state.config.lock().unwrap();
        *cfg = incoming.clone();
        if let Err(e) = cfg.save() {
            return json_err(500, e.message());
        }
    }
    json_ok(json!({"ok": true}))
}

fn api_icon(query: &str, state: &Arc<State>) -> (u16, &'static str, Vec<u8>) {
    let Some(id) = query_param(query, "id") else {
        return json_err(400, "missing id");
    };
    let idx = state.index.lock().unwrap();
    let Some(tool) = idx.get(&id) else {
        return json_err(404, "unknown tool");
    };
    let Some(path) = tool.icon_path.as_ref() else {
        return json_err(404, "no icon");
    };
    let path = PathBuf::from(path);
    // Only serve icons that belong to an indexed tool path.
    let tool_path = PathBuf::from(&tool.path);
    let allowed = path.starts_with(&tool_path)
        || tool_path.parent().is_some_and(|p| path.starts_with(p));
    if !allowed {
        return json_err(403, "icon path not allowed");
    }
    match fs::read(&path) {
        Ok(bytes) => {
            let ctype = if path.extension().and_then(|s| s.to_str()) == Some("svg") {
                "image/svg+xml"
            } else {
                "image/png"
            };
            (200, ctype, bytes)
        }
        Err(_) => json_err(404, "icon unreadable"),
    }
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
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(body).map_err(|e| e.to_string())?;
    Ok(())
}
