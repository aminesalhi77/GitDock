use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime};

/// Debounced mtime polling. Access-only reads that do not change mtime are ignored.
/// Gated by the `watch` cargo feature at the call site.
pub fn start_poll_watcher(
    roots: Vec<PathBuf>,
    debounce: Duration,
    running: Arc<AtomicBool>,
    mut on_change: impl FnMut() + Send + 'static,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut last = snapshot(&roots);
        let mut dirty_since: Option<SystemTime> = None;
        while running.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_secs(2));
            if !running.load(Ordering::SeqCst) {
                break;
            }
            let now = snapshot(&roots);
            if now != last {
                last = now;
                dirty_since = Some(SystemTime::now());
            }
            if let Some(since) = dirty_since {
                if SystemTime::now().duration_since(since).unwrap_or_default() >= debounce {
                    dirty_since = None;
                    on_change();
                }
            }
        }
    })
}

fn snapshot(roots: &[PathBuf]) -> HashMap<PathBuf, (u64, u64)> {
    let mut map = HashMap::new();
    for root in roots {
        shallow_mtime(root, 0, 3, &mut map);
    }
    map
}

fn shallow_mtime(path: &Path, depth: u32, max: u32, map: &mut HashMap<PathBuf, (u64, u64)>) {
    if depth > max {
        return;
    }
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    map.insert(path.to_path_buf(), (mtime, meta.len()));
    if !meta.is_dir() || depth == max {
        return;
    }
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if matches!(
        name,
        "node_modules" | "target" | ".git" | ".venv" | "venv" | "__pycache__" | ".cache"
    ) {
        return;
    }
    let Ok(rd) = fs::read_dir(path) else {
        return;
    };
    for ent in rd.flatten().take(256) {
        shallow_mtime(&ent.path(), depth + 1, max, map);
    }
}
