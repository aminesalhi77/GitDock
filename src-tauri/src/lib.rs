use std::sync::Arc;

use gitdock_core::config::AppConfig;
use gitdock_core::discover::{DiscoverRelease, DiscoverRepo, DownloadProgress, RepoWatchers};
use gitdock_core::service::AppState;
use gitdock_core::tool::Tool;
use tauri::Manager;

async fn block_db<T, F>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command(rename_all = "snake_case")]
fn list_tools(state: tauri::State<Arc<AppState>>, q: Option<String>, filter: Option<String>) -> Vec<Tool> {
    state.list_tools(&q.unwrap_or_default(), &filter.unwrap_or_else(|| "all".into()))
}

#[tauri::command(rename_all = "snake_case")]
fn get_status(state: tauri::State<Arc<AppState>>) -> gitdock_core::ScanStatus {
    state.status()
}

#[tauri::command(rename_all = "snake_case")]
fn get_config(state: tauri::State<Arc<AppState>>) -> AppConfig {
    state.get_config()
}

#[tauri::command(rename_all = "snake_case")]
async fn save_config(state: tauri::State<'_, Arc<AppState>>, config: AppConfig) -> Result<(), String> {
    let state = state.inner().clone();
    block_db(move || state.put_config(config).map_err(|e| e.message().to_string())).await
}

#[tauri::command(rename_all = "snake_case")]
fn scan_now(state: tauri::State<Arc<AppState>>) -> Result<(), String> {
    state.start_scan();
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn launch_tool(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    confirm: bool,
) -> Result<(), String> {
    let state = state.inner().clone();
    block_db(move || state.launch_id(&id, confirm).map_err(|e| e.message().to_string())).await
}

#[tauri::command(rename_all = "snake_case")]
fn pin_tool(state: tauri::State<Arc<AppState>>, id: String) -> Result<String, String> {
    state
        .pin_id(&id)
        .map(|p| p.to_string_lossy().into_owned())
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
async fn set_favorite(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    favorite: Option<bool>,
) -> Result<bool, String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .set_favorite(&id, favorite)
            .map_err(|e| e.message().to_string())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
async fn forget_tool(state: tauri::State<'_, Arc<AppState>>, id: String) -> Result<(), String> {
    let state = state.inner().clone();
    block_db(move || state.forget(&id).map_err(|e| e.message().to_string())).await
}

#[tauri::command(rename_all = "snake_case")]
async fn set_trusted(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    trusted: bool,
) -> Result<bool, String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .set_trusted(&id, trusted)
            .map_err(|e| e.message().to_string())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
fn open_editor(state: tauri::State<Arc<AppState>>, id: String) -> Result<(), String> {
    state
        .open_editor_id(&id)
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
async fn check_updates(state: tauri::State<'_, Arc<AppState>>) -> Result<usize, String> {
    let state = state.inner().clone();
    block_db(move || state.check_updates().map_err(|e| e.message().to_string())).await
}

#[tauri::command(rename_all = "snake_case")]
async fn set_launch_opts(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
    working_dir: Option<String>,
    env_vars: Option<std::collections::BTreeMap<String, String>>,
) -> Result<(), String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .set_launch_opts(&id, working_dir, env_vars.unwrap_or_default())
            .map_err(|e| e.message().to_string())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
fn open_folder(state: tauri::State<Arc<AppState>>, id: String) -> Result<(), String> {
    state
        .open_folder_id(&id)
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn open_readme(state: tauri::State<Arc<AppState>>, id: String) -> Result<(), String> {
    state
        .open_readme_id(&id)
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn open_github(state: tauri::State<Arc<AppState>>, id: String) -> Result<(), String> {
    state
        .open_github_id(&id)
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn open_github_page(
    state: tauri::State<Arc<AppState>>,
    owner: String,
    repo: String,
    page: Option<String>,
) -> Result<(), String> {
    state
        .open_github_page(&owner, &repo, &page.unwrap_or_else(|| "view".into()))
        .map_err(|e| e.message().to_string())
}

// Async + spawn_blocking: a plain (sync) Tauri command runs on the UI thread, so a
// slow GitHub request would freeze the whole window while the spinner turns.
#[tauri::command(rename_all = "snake_case")]
async fn discover_search(
    state: tauri::State<'_, Arc<AppState>>,
    q: String,
    category: Option<String>,
) -> Result<Vec<DiscoverRepo>, String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .discover_search(&q, &category.unwrap_or_else(|| "all".into()))
            .map_err(|e| e.message().to_string())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
async fn discover_trending(
    state: tauri::State<'_, Arc<AppState>>,
    category: Option<String>,
) -> Result<Vec<DiscoverRepo>, String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .discover_trending(&category.unwrap_or_else(|| "all".into()))
            .map_err(|e| e.message().to_string())
    })
    .await
}

/// Watcher counts for "owner/repo" names. Never fails: a repo whose count cannot be read
/// is simply missing from the result.
#[tauri::command(rename_all = "snake_case")]
async fn discover_watchers(
    state: tauri::State<'_, Arc<AppState>>,
    repos: Vec<String>,
) -> Result<Vec<RepoWatchers>, String> {
    let state = state.inner().clone();
    block_db(move || Ok(state.discover_watchers(&repos))).await
}

#[tauri::command(rename_all = "snake_case")]
async fn discover_icon(
    state: tauri::State<'_, Arc<AppState>>,
    owner: String,
    url: Option<String>,
) -> Result<String, String> {
    let state = state.inner().clone();
    block_db(move || {
        let (bytes, ctype) = state
            .discover_icon(&owner, url.as_deref().unwrap_or(""))
            .map_err(|e| e.message().to_string())?;
        Ok(format!("data:{ctype};base64,{}", b64(&bytes)))
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
async fn discover_assets(
    state: tauri::State<'_, Arc<AppState>>,
    owner: String,
    repo: String,
) -> Result<DiscoverRelease, String> {
    let state = state.inner().clone();
    block_db(move || {
        state
            .discover_assets(&owner, &repo)
            .map_err(|e| e.message().to_string())
    })
    .await
}

#[tauri::command(rename_all = "snake_case")]
fn start_download(
    state: tauri::State<Arc<AppState>>,
    url: String,
    filename: String,
    owner: String,
    repo: String,
    description: Option<String>,
    extract: Option<bool>,
) -> Result<(), String> {
    state
        .start_download(
            url,
            filename,
            owner,
            repo,
            description,
            extract.unwrap_or(false),
        )
        .map_err(|e| e.message().to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn download_progress(state: tauri::State<Arc<AppState>>) -> DownloadProgress {
    state.download_progress()
}

#[tauri::command(rename_all = "snake_case")]
fn cancel_download(state: tauri::State<Arc<AppState>>) -> Result<(), String> {
    state.cancel_download();
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn tool_icon(state: tauri::State<'_, Arc<AppState>>, id: String) -> Result<String, String> {
    let state = state.inner().clone();
    block_db(move || {
        let (bytes, ctype) = state.icon_bytes(&id).map_err(|e| e.message().to_string())?;
        Ok(format!("data:{ctype};base64,{}", b64(&bytes)))
    })
    .await
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        let n = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(T[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < bytes.len() {
            out.push(T[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if let Ok(dir) = app.path().app_data_dir() {
                std::fs::create_dir_all(&dir)?;
                std::env::set_var("GITDOCK_DATA_DIR", &dir);
            }
            let state = Arc::new(AppState::load());
            state.start_scan();
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_tools,
            get_status,
            get_config,
            save_config,
            scan_now,
            launch_tool,
            pin_tool,
            set_favorite,
            forget_tool,
            set_trusted,
            open_editor,
            check_updates,
            set_launch_opts,
            open_folder,
            open_readme,
            open_github,
            open_github_page,
            tool_icon,
            discover_search,
            discover_trending,
            discover_watchers,
            discover_icon,
            discover_assets,
            start_download,
            download_progress,
            cancel_download
        ])
        .run(tauri::generate_context!())
        .expect("error while running GitDock");
}
