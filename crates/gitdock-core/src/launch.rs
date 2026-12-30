use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::discover::is_non_executable_name;
use crate::error::{Error, Result};
use crate::scan::split_exec;
use crate::tool::{LaunchMode, RunIntent, Tool, ToolKind};

#[derive(Debug)]
pub enum LaunchOutcome {
    Spawned,
    OpenedReadme,
    OpenedGitHub,
}

pub fn launch(tool: &Tool, confirmed: bool) -> Result<LaunchOutcome> {
    if !tool.trusted && !confirmed {
        return Err(Error::new(format!(
            "untrusted: confirmation required to run: {}",
            tool.launch_command
        )));
    }

    // Empty command, missing runtime, or Inspect/docs plans never exec.
    // Start must not silently open the README — that is its own action.
    if should_inspect(tool) {
        return Err(Error::new(inspect_message(tool)));
    }
    if is_docs_launch(&tool.launch_command) {
        return Err(Error::new(
            "refusing to launch a documentation file — inspect the README instead",
        ));
    }
    if let Some(name) = data_file_name(tool) {
        return Err(Error::new(format!(
            "This download is not a program ({name}). The latest release had no installable binary for this OS. Forget it, then use View on GitHub."
        )));
    }
    if is_random_python_launch(tool) {
        return Err(Error::new(
            "refusing to launch a helper Python file — inspect the README instead",
        ));
    }

    match tool.kind {
        ToolKind::Appimage => {
            #[cfg(target_os = "linux")]
            {
                launch_appimage(tool)
            }
            #[cfg(not(target_os = "linux"))]
            {
                launch_direct(tool)
            }
        }
        _ => {
            if tool.path.ends_with(".app") && tool.launch_mode == LaunchMode::Gui {
                crate::platform::open_target(&tool.path)?;
                return Ok(LaunchOutcome::Spawned);
            }
            match tool.launch_mode {
                LaunchMode::Terminal => launch_in_terminal(tool),
                LaunchMode::Gui => launch_direct(tool),
            }
        }
    }
}

fn should_inspect(tool: &Tool) -> bool {
    if tool.launch_command.trim().is_empty() {
        return true;
    }
    if tool.plan_status == "missing-runtime" || tool.plan_status == "inspect" {
        return true;
    }
    matches!(tool.intent, RunIntent::DocsOnly | RunIntent::Inspect)
}

fn inspect_message(tool: &Tool) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(c) = tool.caveat.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(c.to_string());
    }
    let missing: Vec<&str> = tool
        .host_needs
        .iter()
        .filter(|n| !n.found)
        .map(|n| n.name.as_str())
        .collect();
    if !missing.is_empty() {
        parts.push(format!("Missing: {}", missing.join(", ")));
    }
    if let Some(entry) = tool
        .entry_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        parts.push(format!("Entry: {entry}"));
    }
    if parts.is_empty() {
        parts.push(match tool.intent {
            RunIntent::DocsOnly => "Docs-only repository — open the README.".into(),
            RunIntent::GuiGame => "Godot project — install Godot to run.".into(),
            RunIntent::DevServer => "Web app — install npm dependencies to run.".into(),
            RunIntent::Cli => "CLI project — install the required runtime, then Launch.".into(),
            RunIntent::Inspect => "Inspect this repository — no single default command.".into(),
            _ => "Nothing to launch — inspect the README or GitHub page.".into(),
        });
    }
    parts.push("Open the README or install the required runtime.".into());
    parts.join(" ")
}

fn is_random_python_launch(tool: &Tool) -> bool {
    let argv = split_exec(&tool.launch_command);
    if argv.is_empty() {
        return false;
    }
    let interp = argv[0].to_ascii_lowercase();
    let script = if interp.contains("python") {
        match argv.get(1) {
            Some(s) => s.as_str(),
            None => "",
        }
    } else {
        argv[0].as_str()
    };
    let path = Path::new(script);
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "py" {
        return false;
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let hint = tool
        .github_repo
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(tool.name.as_str())
        .to_ascii_lowercase();
    let hint = hint.trim_end_matches(".git");
    if matches!(
        stem.as_str(),
        "main" | "cli" | "app" | "run" | "__main__" | "start" | "launch"
    ) {
        return false;
    }
    if !hint.is_empty() && (stem == hint || stem.starts_with(&format!("{hint}-"))) {
        return false;
    }
    true
}

fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
        .to_string()
}

fn data_file_name(tool: &Tool) -> Option<String> {
    let argv = split_exec(&tool.launch_command);
    let mut candidates: Vec<&str> = vec![&tool.path];
    if let Some(first) = argv.first() {
        candidates.push(first.as_str());
    }
    for p in candidates {
        let name = file_name_of(p);
        if is_non_executable_name(&name) {
            return Some(name);
        }
        if looks_like_json_or_text(Path::new(p)) {
            return Some(name);
        }
    }
    None
}

fn looks_like_json_or_text(path: &Path) -> bool {
    let Ok(mut f) = fs::File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 64];
    let Ok(n) = f.read(&mut buf) else {
        return false;
    };
    if n == 0 {
        return false;
    }
    let first = buf[..n]
        .iter()
        .copied()
        .find(|b| !b.is_ascii_whitespace())
        .unwrap_or(0);
    first == b'{' || first == b'['
}

fn is_docs_launch(command: &str) -> bool {
    let argv = split_exec(command);
    if argv.is_empty() {
        return false;
    }
    argv.iter().any(|arg| {
        let name = Path::new(arg)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(arg)
            .to_ascii_lowercase();
        name.ends_with(".md")
            || name.ends_with(".markdown")
            || name.ends_with(".rst")
            || name == "readme"
            || name.starts_with("readme.")
            || name == "setup.py"
            || name == "conftest.py"
    })
}

fn apply_cwd_and_env(cmd: &mut Command, tool: &Tool) {
    if let Some(wd) = tool.working_dir.as_ref().filter(|s| !s.is_empty()) {
        cmd.current_dir(wd);
    } else if Path::new(&tool.path).is_dir() {
        cmd.current_dir(&tool.path);
    } else if let Some(parent) = Path::new(&tool.path).parent() {
        cmd.current_dir(parent);
    }
    for (k, v) in &tool.env_vars {
        cmd.env(k, v);
    }
}

fn launch_direct(tool: &Tool) -> Result<LaunchOutcome> {
    let argv = split_exec(&tool.launch_command);
    if argv.is_empty() {
        return Err(Error::new("empty launch command"));
    }
    let mut cmd = Command::new(&argv[0]);
    if argv.len() > 1 {
        cmd.args(&argv[1..]);
    }
    apply_cwd_and_env(&mut cmd, tool);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| Error::new(format!("failed to spawn {}: {e}", argv[0])))?;
    thread::sleep(Duration::from_millis(180));
    match child.try_wait() {
        Ok(Some(status)) if !status.success() => {
            let mut err = String::new();
            if let Some(mut s) = child.stderr.take() {
                let _ = s.read_to_string(&mut err);
            }
            Err(Error::new(format!(
                "command exited {}: {}",
                status.code().unwrap_or(-1),
                err.trim()
            )))
        }
        Ok(_) => Ok(LaunchOutcome::Spawned),
        Err(e) => Err(Error::new(e.to_string())),
    }
}

#[cfg(target_os = "linux")]
fn launch_appimage(tool: &Tool) -> Result<LaunchOutcome> {
    let argv = split_exec(&tool.launch_command);
    let path = argv
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&tool.path));
    ensure_executable(&path)?;
    let mut cmd = Command::new(&path);
    apply_cwd_and_env(&mut cmd, tool);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| Error::new(format!("failed to start AppImage: {e}")))?;
    thread::sleep(Duration::from_millis(220));
    match child.try_wait() {
        Ok(Some(status)) if !status.success() => {
            let mut err = String::new();
            if let Some(mut s) = child.stderr.take() {
                let _ = s.read_to_string(&mut err);
            }
            let lower = err.to_ascii_lowercase();
            if lower.contains("fuse") {
                Err(Error::new(
                    "This AppImage needs FUSE (libfuse) to run. Install fuse3 or extract the image with --appimage-extract-and-run if the build supports it.".to_string(),
                ))
            } else {
                Err(Error::new(format!(
                    "AppImage exited {}: {}",
                    status.code().unwrap_or(-1),
                    err.trim()
                )))
            }
        }
        Ok(_) => Ok(LaunchOutcome::Spawned),
        Err(e) => Err(Error::new(e.to_string())),
    }
}

fn ensure_executable(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = fs::metadata(path)?;
        let mode = meta.permissions().mode();
        if mode & 0o111 == 0 {
            let mut perms = meta.permissions();
            perms.set_mode(mode | 0o755);
            fs::set_permissions(path, perms)?;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

fn launch_in_terminal(tool: &Tool) -> Result<LaunchOutcome> {
    let argv = split_exec(&tool.launch_command);
    if argv.is_empty() {
        return Err(Error::new("empty launch command"));
    }
    let (program, args) = crate::platform::resolve_terminal().ok_or_else(|| {
        Error::new(
            "no terminal emulator found (tried $TERMINAL, then the platform fallback list)",
        )
    })?;
    let mut cmd = Command::new(&program);
    cmd.args(&args);
    cmd.args(&argv);
    apply_cwd_and_env(&mut cmd, tool);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn()
        .map_err(|e| Error::new(format!("failed to open terminal {program}: {e}")))?;
    Ok(LaunchOutcome::Spawned)
}

pub fn command_exists(name: &str) -> bool {
    if name.contains('/') {
        return Path::new(name).is_file();
    }
    let Ok(path) = std::env::var("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path) {
        if dir.join(name).is_file() {
            return true;
        }
    }
    false
}

pub fn open_path(path: &Path) -> Result<()> {
    crate::platform::open_target(&path.to_string_lossy())
}

pub fn open_url(url: &str) -> Result<()> {
    crate::platform::open_target(url)
}

pub fn open_readme_or_github(tool: &Tool) -> Result<LaunchOutcome> {
    let path = Path::new(&tool.path);
    let dir = if path.is_dir() {
        Some(path.to_path_buf())
    } else if path.is_file() {
        path.parent().map(Path::to_path_buf)
    } else {
        None
    };
    if let Some(dir) = dir.as_ref() {
        for name in ["README.md", "README", "readme.md", "README.txt"] {
            let p = dir.join(name);
            if p.is_file() {
                open_path(&p)?;
                return Ok(LaunchOutcome::OpenedReadme);
            }
        }
    }
    if let Some(url) = tool.github_url() {
        open_url(&url)?;
        return Ok(LaunchOutcome::OpenedGitHub);
    }
    if let Some(dir) = dir {
        open_path(&dir)?;
        return Ok(LaunchOutcome::OpenedReadme);
    }
    Err(Error::new(inspect_message(tool)))
}

pub fn open_folder(tool: &Tool) -> Result<()> {
    let p = Path::new(&tool.path);
    let dir = if p.is_dir() {
        p
    } else {
        p.parent().unwrap_or(p)
    };
    open_path(dir)
}

/// Open the tool path in `$EDITOR`, then `code`, then the platform opener.
pub fn open_in_editor(tool: &Tool) -> Result<()> {
    let p = Path::new(&tool.path);
    let target = if p.is_dir() {
        p.to_path_buf()
    } else {
        p.parent().unwrap_or(p).to_path_buf()
    };
    if let Ok(ed) = std::env::var("EDITOR") {
        let ed = ed.trim();
        if !ed.is_empty() {
            let mut parts = ed.split_whitespace();
            if let Some(bin) = parts.next() {
                let mut cmd = Command::new(bin);
                cmd.args(parts);
                cmd.arg(&target);
                cmd.stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
    }
    for bin in ["code", "codium", "cursor", "nvim", "vim", "nano"] {
        if !command_exists(bin) {
            continue;
        }
        let mut cmd = Command::new(bin);
        cmd.arg(&target);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cmd.spawn().is_ok() {
            return Ok(());
        }
    }
    open_path(&target)
}

/// Read-only-ish remote check: `git fetch --dry-run` (does not run the tool).
pub fn repo_has_remote_updates(dir: &Path) -> bool {
    let git = dir.join(".git");
    if !git.exists() {
        return false;
    }
    if !command_exists("git") {
        return false;
    }
    let path = dir.to_string_lossy().into_owned();
    let out = Command::new("git")
        .args(["-C", &path, "fetch", "--dry-run"])
        .stdin(Stdio::null())
        .output();
    let Ok(out) = out else {
        return false;
    };
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    combined.contains(" -> ") || combined.contains("[new ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::ToolKind;

    fn untrusted_tool() -> Tool {
        Tool {
            id: "x".into(),
            name: "x".into(),
            path: "/tmp/x".into(),
            kind: ToolKind::Binary,
            launch_command: "/bin/true".into(),
            confidence_score: 0.2,
            trusted: false,
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/tmp".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn untrusted_requires_confirm() {
        let t = untrusted_tool();
        let err = launch(&t, false).unwrap_err();
        assert!(err.message().contains("confirmation required"));
        assert!(err.message().contains("/bin/true"));
    }

    #[test]
    fn empty_command_does_not_exec() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.kind = ToolKind::Repo;
        t.launch_command.clear();
        t.path = "/tmp/gitdock-missing-repo-path".into();
        t.caveat = Some("Godot 4 project — install Godot to run".into());
        t.intent = RunIntent::GuiGame;
        t.plan_status = "missing-runtime".into();
        t.entry_path = Some("game/project.godot".into());
        t.host_needs = vec![crate::tool::HostNeed {
            name: "Godot".into(),
            found: false,
        }];
        let err = launch(&t, true).unwrap_err();
        assert!(err.message().contains("install Godot"));
        assert!(err.message().contains("Missing: Godot"));
        assert!(err.message().contains("Entry: game/project.godot"));
        assert!(!err.message().contains("no runnable command for this repo"));
        assert!(!err.message().contains("no binary, Godot project, Cargo"));
    }

    #[test]
    fn go_cmd_missing_runtime_is_inspect_not_dead_end() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.kind = ToolKind::Repo;
        t.launch_command.clear();
        t.path = "/tmp/gitdock-missing-go".into();
        t.intent = RunIntent::Cli;
        t.plan_status = "missing-runtime".into();
        t.caveat = Some("Go project — install Go to run".into());
        t.entry_path = Some("cmd/nuclei/main.go".into());
        t.host_needs = vec![crate::tool::HostNeed {
            name: "Go".into(),
            found: false,
        }];
        let err = launch(&t, true).unwrap_err();
        assert!(err.message().contains("install Go"));
        assert!(err.message().contains("cmd/nuclei/main.go"));
        assert!(!err.message().contains("no runnable command for this repo"));
    }

    #[test]
    fn npm_missing_node_modules_does_not_exec_or_dead_end() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.kind = ToolKind::Repo;
        t.launch_command = "npm run dev".into();
        t.path = "/tmp/gitdock-missing-nm".into();
        t.intent = RunIntent::DevServer;
        t.plan_status = "missing-runtime".into();
        t.caveat = Some("Run npm install first".into());
        t.host_needs = vec![crate::tool::HostNeed {
            name: "node_modules".into(),
            found: false,
        }];
        let err = launch(&t, true).unwrap_err();
        assert!(err.message().contains("npm install"));
        assert!(err.message().contains("node_modules"));
        assert!(!err.message().contains("no runnable command for this repo"));
    }

    #[test]
    fn ready_go_cmd_is_not_inspect() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.kind = ToolKind::Repo;
        t.launch_command = "go run ./cmd/nuclei".into();
        t.intent = RunIntent::Cli;
        t.plan_status = "ready".into();
        t.entry_path = Some("cmd/nuclei/main.go".into());
        assert!(!should_inspect(&t));
    }

    #[test]
    fn refuses_json_download() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.path = "/home/cheester/Applications/GitDock/feature-catalog.json".into();
        t.launch_command = t.path.clone();
        let err = launch(&t, true).unwrap_err();
        assert!(err.message().to_ascii_lowercase().contains("not a program"));
        assert!(err.message().contains("feature-catalog.json"));
        assert!(!err.message().contains("Permission denied"));
        assert!(!err.message().contains("no runnable command for this repo"));
    }

    #[test]
    fn refuses_readme_and_setup_py() {
        let mut t = untrusted_tool();
        t.trusted = true;
        t.kind = ToolKind::Repo;
        t.launch_command = "/tmp/hello/README.md".into();
        assert!(launch(&t, true).unwrap_err().message().contains("documentation"));
        t.launch_command = "python3 setup.py".into();
        assert!(launch(&t, true).unwrap_err().message().contains("documentation"));
        t.launch_command = "/tmp/hello/helper.py".into();
        t.github_repo = Some("hello".into());
        t.name = "hello".into();
        assert!(launch(&t, true).unwrap_err().message().contains("helper Python"));
    }
}
