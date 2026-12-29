use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::error::{Error, Result};
use crate::scan::split_exec;
use crate::tool::{LaunchMode, Tool, ToolKind};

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

    match tool.kind {
        ToolKind::Appimage => launch_appimage(tool),
        ToolKind::Repo if tool.launch_command.trim().is_empty() => open_readme_or_github(tool),
        _ => match tool.launch_mode {
            LaunchMode::Terminal => launch_in_terminal(tool),
            LaunchMode::Gui => launch_direct(tool),
        },
    }
}

fn launch_direct(tool: &Tool) -> Result<LaunchOutcome> {
    let argv = split_exec(&tool.launch_command);
    if argv.is_empty() {
        return open_readme_or_github(tool);
    }
    let mut cmd = Command::new(&argv[0]);
    if argv.len() > 1 {
        cmd.args(&argv[1..]);
    }
    if let Some(parent) = Path::new(&tool.path).parent() {
        cmd.current_dir(parent);
    }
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

fn launch_appimage(tool: &Tool) -> Result<LaunchOutcome> {
    let argv = split_exec(&tool.launch_command);
    let path = argv
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&tool.path));
    ensure_executable(&path)?;
    let mut cmd = Command::new(&path);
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
    let term = resolve_terminal().ok_or_else(|| {
        Error::new(
            "no terminal emulator found (tried $TERMINAL, x-terminal-emulator, gnome-terminal, konsole, alacritty, kitty, xterm)",
        )
    })?;
    let mut cmd = Command::new(&term.program);
    cmd.args(&term.args);
    cmd.args(&argv);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn()
        .map_err(|e| Error::new(format!("failed to open terminal {}: {e}", term.program)))?;
    Ok(LaunchOutcome::Spawned)
}

struct Terminal {
    program: String,
    args: Vec<String>,
}

fn resolve_terminal() -> Option<Terminal> {
    if let Ok(t) = std::env::var("TERMINAL") {
        if !t.is_empty() && command_exists(&t) {
            return Some(Terminal {
                program: t,
                args: vec!["-e".into()],
            });
        }
    }
    const CANDIDATES: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("alacritty", &["-e"]),
        ("kitty", &[]),
        ("xterm", &["-e"]),
    ];
    for (name, args) in CANDIDATES {
        if command_exists(name) {
            return Some(Terminal {
                program: (*name).into(),
                args: args.iter().map(|s| (*s).to_string()).collect(),
            });
        }
    }
    None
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
    open_with_xdg(&path.to_string_lossy())
}

pub fn open_url(url: &str) -> Result<()> {
    open_with_xdg(url)
}

fn open_with_xdg(target: &str) -> Result<()> {
    for prog in ["xdg-open", "gio", "firefox", "chromium"] {
        if !command_exists(prog) {
            continue;
        }
        let mut cmd = Command::new(prog);
        if prog == "gio" {
            cmd.args(["open", target]);
        } else {
            cmd.arg(target);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cmd.spawn().is_ok() {
            return Ok(());
        }
    }
    Err(Error::new(format!("could not open {target}")))
}

pub fn open_readme_or_github(tool: &Tool) -> Result<LaunchOutcome> {
    let dir = if Path::new(&tool.path).is_dir() {
        PathBuf::from(&tool.path)
    } else {
        Path::new(&tool.path)
            .parent()
            .unwrap_or_else(|| Path::new(&tool.path))
            .to_path_buf()
    };
    for name in ["README.md", "README", "readme.md", "README.txt"] {
        let p = dir.join(name);
        if p.is_file() {
            open_path(&p)?;
            return Ok(LaunchOutcome::OpenedReadme);
        }
    }
    if let Some(url) = tool.github_url() {
        open_url(&url)?;
        return Ok(LaunchOutcome::OpenedGitHub);
    }
    open_path(&dir)?;
    Ok(LaunchOutcome::OpenedReadme)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, ToolKind};

    fn untrusted_tool() -> Tool {
        Tool {
            id: "x".into(),
            name: "x".into(),
            path: "/tmp/x".into(),
            kind: ToolKind::Binary,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: None,
            icon_path: None,
            launch_command: "/bin/true".into(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.2,
            trusted: false,
            favorite: false,
            tags: vec![],
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/tmp".into(),
        }
    }

    #[test]
    fn untrusted_requires_confirm() {
        let t = untrusted_tool();
        let err = launch(&t, false).unwrap_err();
        assert!(err.message().contains("confirmation required"));
    }
}
