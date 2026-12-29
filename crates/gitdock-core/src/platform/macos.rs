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
        let local_bin = home.join(".local").join("bin");
        if local_bin.is_dir() && !roots.iter().any(|r| r == &local_bin) {
            roots.push(local_bin);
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
    }
    roots
}

pub fn desktop_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join("Desktop")).filter(|p| p.is_dir())
}

pub fn pin_tool(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    let home = home_dir().ok_or_else(|| Error::new("HOME is not set"))?;
    let apps = home.join("Applications");
    fs::create_dir_all(&apps)?;
    let bundle = apps.join(format!("GitDock-{}.app", slugify(&tool.name)));
    write_app_bundle(&bundle, tool)?;
    if also_desktop {
        if let Some(desk) = desktop_dir() {
            let dest = desk.join(bundle.file_name().unwrap_or_default());
            let _ = copy_dir(&bundle, &dest);
        }
    }
    Ok(bundle)
}

pub fn write_app_bundle(bundle: &Path, tool: &Tool) -> Result<()> {
    let macos_dir = bundle.join("Contents").join("MacOS");
    fs::create_dir_all(&macos_dir)?;
    let ident = format!("dev.gitdock.{}", slugify(&tool.name));
    fs::write(
        bundle.join("Contents").join("Info.plist"),
        info_plist(&tool.name, &ident),
    )?;
    let launcher = macos_dir.join("launch");
    fs::write(&launcher, launch_script(tool))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&launcher)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&launcher, perms)?;
    }
    Ok(())
}

pub fn info_plist(name: &str, ident: &str) -> String {
    let escaped = xml_escape(name);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>{escaped}</string>
  <key>CFBundleDisplayName</key>
  <string>{escaped}</string>
  <key>CFBundleIdentifier</key>
  <string>{ident}</string>
  <key>CFBundleVersion</key>
  <string>1</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>launch</string>
</dict>
</plist>
"#
    )
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn launch_script(tool: &Tool) -> String {
    let mut prelude = String::new();
    if let Some(wd) = tool.working_dir.as_ref().filter(|s| !s.is_empty()) {
        prelude.push_str(&format!("cd {}\n", sh_quote(wd)));
    }
    for (k, v) in &tool.env_vars {
        prelude.push_str(&format!("export {k}={}\n", sh_quote(v)));
    }
    let argv = split_exec(&tool.launch_command);
    let body = if argv.is_empty() {
        format!("open {}\n", sh_quote(&tool.path))
    } else if tool.path.ends_with(".app") || Path::new(&tool.path).extension().is_some_and(|e| e == "app")
    {
        format!("open -a {}\n", sh_quote(&tool.path))
    } else {
        let joined = argv.iter().map(|a| sh_quote(a)).collect::<Vec<_>>().join(" ");
        format!("exec {joined}\n")
    };
    format!("#!/bin/sh\n{prelude}{body}")
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for ent in fs::read_dir(src)? {
        let ent = ent?;
        let to = dst.join(ent.file_name());
        let ty = ent.file_type()?;
        if ty.is_dir() {
            copy_dir(&ent.path(), &to)?;
        } else {
            fs::copy(ent.path(), to)?;
        }
    }
    Ok(())
}

pub fn resolve_terminal() -> Option<(String, Vec<String>)> {
    if let Ok(t) = std::env::var("TERMINAL") {
        if !t.is_empty() && command_exists(&t) {
            return Some((t, vec!["-e".into()]));
        }
    }
    for (name, args) in [
        ("kitty", vec![]),
        ("alacritty", vec!["-e".into()]),
        ("iTerm2", vec![]),
    ] {
        if command_exists(name) {
            return Some((name.into(), args));
        }
    }
    if command_exists("open") {
        return Some(("open".into(), vec!["-a".into(), "Terminal".into()]));
    }
    None
}

pub fn open_target(target: &str) -> Result<()> {
    if !command_exists("open") {
        return Err(Error::new("open is not available"));
    }
    let mut cmd = Command::new("open");
    if target.ends_with(".app") {
        cmd.arg("-a");
    }
    cmd.arg(target);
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
            path: "/Applications/Cool Tool.app".into(),
            kind: ToolKind::Binary,
            github_owner: None,
            github_repo: None,
            remote_url: None,
            description: None,
            icon_path: None,
            launch_command: "/Applications/Cool Tool.app".into(),
            launch_mode: LaunchMode::Gui,
            confidence_score: 0.9,
            trusted: true,
            favorite: false,
            tags: vec![],
            last_seen: "2020-01-01T00:00:00Z".into(),
            source_scan_root: "/Applications".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn plist_contains_bundle_keys() {
        let p = info_plist("Cool Tool", "dev.gitdock.cool-tool");
        assert!(p.contains("CFBundleName"));
        assert!(p.contains("Cool Tool"));
        assert!(p.contains("dev.gitdock.cool-tool"));
    }

    #[test]
    fn script_uses_open_dash_a_for_app() {
        let s = launch_script(&sample());
        assert!(s.contains("open -a"), "{s}");
        assert!(s.starts_with("#!/bin/sh"));
    }
}
