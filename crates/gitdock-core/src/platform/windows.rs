use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::desktop::slugify;
use crate::error::{Error, Result};
use crate::launch::command_exists;
use crate::paths::home_dir;
use crate::scan::split_exec;
use crate::tool::Tool;

pub fn default_scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = home_dir() {
        for extra in crate::platform::common_project_roots(&home) {
            if !roots.iter().any(|r| r == &extra) {
                roots.push(extra);
            }
        }
        let local = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        for extra in [
            local.join("Programs"),
            home.join("source").join("repos"),
            home.join("Documents").join("GitHub"),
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
        let local = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        roots.push(local.join("Programs"));
    }
    roots
}

pub fn desktop_dir() -> Option<PathBuf> {
    if let Some(home) = home_dir() {
        let desk = env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or(home)
            .join("Desktop");
        if desk.is_dir() {
            return Some(desk);
        }
    }
    None
}

pub fn start_menu_dir() -> PathBuf {
    let roaming = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join("AppData").join("Roaming")))
        .unwrap_or_else(|| PathBuf::from("AppData/Roaming"));
    roaming
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("GitDock")
}

pub fn pin_tool(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    let dir = start_menu_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.lnk", slugify(&tool.name)));
    create_shortcut(&path, tool)?;
    if also_desktop {
        if let Some(desk) = desktop_dir() {
            let dest = desk.join(path.file_name().unwrap_or_default());
            let _ = fs::copy(&path, dest);
        }
    }
    Ok(path)
}

pub fn shortcut_ps_command(link: &Path, tool: &Tool) -> String {
    let argv = split_exec(&tool.launch_command);
    let (target, args) = if argv.is_empty() {
        (tool.path.clone(), String::new())
    } else {
        (argv[0].clone(), argv[1..].join(" "))
    };
    let workdir = tool
        .working_dir
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            Path::new(&tool.path)
                .parent()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_else(|| ".".into())
        });
    format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath = {}; $s.Arguments = {}; $s.WorkingDirectory = {}; $s.WindowStyle = 1; $s.Save()",
        ps_quote(&link.to_string_lossy()),
        ps_quote(&target),
        ps_quote(&args),
        ps_quote(&workdir),
    )
}

fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn create_shortcut(link: &Path, tool: &Tool) -> Result<()> {
    let ps = shortcut_ps_command(link, tool);
    for exe in ["powershell.exe", "powershell", "pwsh"] {
        if !command_exists(exe) {
            continue;
        }
        let status = Command::new(exe)
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .status();
        if matches!(status, Ok(s) if s.success()) && link.exists() {
            return Ok(());
        }
    }
    // Fallback so pinning still works without COM: a Start-Menu batch file.
    let bat = link.with_extension("bat");
    fs::write(&bat, bat_launcher(tool))?;
    if !link.exists() {
        let _ = fs::copy(&bat, link);
    }
    Ok(())
}

pub fn bat_launcher(tool: &Tool) -> String {
    let argv = split_exec(&tool.launch_command);
    let cd = tool
        .working_dir
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(|p| format!("cd /d \"{p}\"\r\n"))
        .unwrap_or_default();
    if argv.is_empty() {
        format!("@echo off\r\n{cd}start \"\" \"{}\"\r\n", tool.path)
    } else {
        let rest = argv
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(" ");
        format!("@echo off\r\n{cd}start \"\" {rest}\r\n")
    }
}

pub fn resolve_terminal() -> Option<(String, Vec<String>)> {
    if let Ok(t) = env::var("TERMINAL") {
        if !t.is_empty() && command_exists(&t) {
            return Some((t, vec!["-e".into()]));
        }
    }
    const CANDIDATES: &[(&str, &[&str])] = &[
        ("wt.exe", &["-d", ".", "--"]),
        ("wt", &["--"]),
        ("powershell.exe", &["-NoExit", "-Command"]),
        ("powershell", &["-NoExit", "-Command"]),
        ("cmd.exe", &["/K"]),
        ("cmd", &["/K"]),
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
    let mut cmd = if command_exists("cmd.exe") || command_exists("cmd") {
        let mut c = Command::new(if command_exists("cmd.exe") {
            "cmd.exe"
        } else {
            "cmd"
        });
        c.args(["/C", "start", "", target]);
        c
    } else if command_exists("explorer.exe") {
        let mut c = Command::new("explorer.exe");
        c.arg(target);
        c
    } else {
        return Err(Error::new(format!("could not open {target}")));
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| Error::new(format!("open failed: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::{LaunchMode, ToolKind};

    fn sample() -> Tool {
        Tool {
            id: "id".into(),
            name: "Cool Tool".into(),
            path: r"C:\Tools\cool.exe".into(),
            kind: ToolKind::Binary,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: None,
            icon_path: None,
            launch_command: r#"C:\Tools\cool.exe --flag"#.into(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.9,
            trusted: true,
            favorite: false,
            tags: vec![],
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: r"C:\Tools".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn powershell_shortcut_contains_com_and_target() {
        let cmd = shortcut_ps_command(Path::new(r"C:\Menu\cool.lnk"), &sample());
        assert!(cmd.contains("WScript.Shell"));
        assert!(cmd.contains("CreateShortcut"));
        assert!(cmd.contains("cool.exe"), "{cmd}");
        assert!(cmd.contains("TargetPath"));
    }

    #[test]
    fn bat_fallback_starts_target() {
        let bat = bat_launcher(&sample());
        assert!(bat.contains("start"));
        assert!(bat.contains("cool.exe"));
    }
}
