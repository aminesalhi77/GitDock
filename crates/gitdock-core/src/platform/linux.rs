use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::desktop::{desktop_body, slugify, validate_desktop};
use crate::error::{Error, Result};
use crate::launch::command_exists;
use crate::paths::{home_dir, xdg_config_home, xdg_data_home};
use crate::tool::Tool;

pub fn default_scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = home_dir() {
        for extra in crate::platform::common_project_roots(&home) {
            if !roots.iter().any(|r| r == &extra) {
                roots.push(extra);
            }
        }
        for extra in [
            home.join(".local").join("bin"),
            xdg_data_home().join("applications"),
        ] {
            if extra.is_dir() && !roots.iter().any(|r| r == &extra) {
                roots.push(extra);
            }
        }
        // Last: shallow probe of `$HOME` itself (depth capped in scan, never unbounded).
        roots.push(home);
    }
    roots
}

pub fn hidden_scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = home_dir() {
        roots.push(home.join(".local").join("bin"));
        roots.push(xdg_data_home().join("applications"));
    }
    roots
}

pub fn desktop_dir() -> Option<PathBuf> {
    if let Some(home) = home_dir() {
        let user_dirs = xdg_config_home().join("user-dirs.dirs");
        if let Ok(text) = fs::read_to_string(&user_dirs) {
            for line in text.lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("XDG_DESKTOP_DIR=") {
                    let raw = rest.trim().trim_matches('"');
                    let expanded = raw.replace("$HOME", &home.to_string_lossy());
                    let path = PathBuf::from(expanded);
                    if path.is_dir() {
                        return Some(path);
                    }
                }
            }
        }
        let fallback = home.join("Desktop");
        if fallback.is_dir() {
            return Some(fallback);
        }
    }
    None
}

pub fn applications_dir() -> PathBuf {
    xdg_data_home().join("applications")
}

pub fn pin_tool(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    let dir = applications_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("gitdock-{}.desktop", slugify(&tool.name)));
    let body = desktop_body(tool);
    validate_desktop(&body)?;
    fs::write(&path, body.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&path)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&path, perms)?;
    }
    if also_desktop {
        if let Some(desk) = desktop_dir() {
            let dest = desk.join(path.file_name().unwrap_or_default());
            let _ = fs::copy(&path, dest);
        }
    }
    Ok(path)
}

pub fn resolve_terminal() -> Option<(String, Vec<String>)> {
    if let Ok(t) = std::env::var("TERMINAL") {
        if !t.is_empty() && command_exists(&t) {
            return Some((t, vec!["-e".into()]));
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
            return Some((
                (*name).into(),
                args.iter().map(|s| (*s).to_string()).collect(),
            ));
        }
    }
    None
}

pub fn open_target(target: &str) -> Result<()> {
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
