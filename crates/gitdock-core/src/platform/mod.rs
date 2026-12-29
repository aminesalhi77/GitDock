//! OS-specific scan roots, launching helpers, and “pin to desktop” implementations.

pub mod linux;
pub mod macos;
pub mod windows;

use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::tool::Tool;

#[cfg(target_os = "linux")]
pub use linux as current;
#[cfg(target_os = "macos")]
pub use macos as current;
#[cfg(target_os = "windows")]
pub use windows as current;
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub use linux as current;

/// Shared first-class project folders under `$HOME` (Linux, macOS, Windows).
pub fn common_project_roots(home: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for name in [
        "Projects",
        "projects",
        "src",
        "source",
        "code",
        "dev",
        "git",
        "GitHub",
        "github",
        "repos",
        "workspace",
        "Developer",
        "Applications",
        "Downloads",
        "Desktop",
        "bin",
        "opt",
        "GitDock",
        "studio",
        "www",
    ] {
        let p = home.join(name);
        if p.is_dir() {
            out.push(p);
        }
    }
    let docs = home.join("Documents");
    for name in ["GitHub", "Projects", "src", "code", "repos", "source"] {
        let p = docs.join(name);
        if p.is_dir() {
            out.push(p);
        }
    }
    out
}

pub fn default_scan_roots() -> Vec<PathBuf> {
    current::default_scan_roots()
}

pub fn hidden_scan_roots() -> Vec<PathBuf> {
    current::hidden_scan_roots()
}

pub fn pin_tool(tool: &Tool, also_desktop: bool) -> Result<PathBuf> {
    current::pin_tool(tool, also_desktop)
}

pub fn resolve_terminal() -> Option<(String, Vec<String>)> {
    current::resolve_terminal()
}

pub fn open_target(target: &str) -> Result<()> {
    current::open_target(target)
}

pub fn desktop_dir() -> Option<PathBuf> {
    current::desktop_dir()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn common_roots_seed_named_folders_only() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let home = std::env::temp_dir().join(format!("gitdock-seeds-{nanos}"));
        fs::create_dir_all(home.join("Projects")).unwrap();
        fs::create_dir_all(home.join("code")).unwrap();
        fs::create_dir_all(home.join("Downloads")).unwrap();
        fs::create_dir_all(home.join("Desktop")).unwrap();
        fs::create_dir_all(home.join("Developer")).unwrap();
        fs::create_dir_all(home.join("Applications")).unwrap();
        let roots = common_project_roots(&home);
        for name in ["Projects", "code", "Downloads", "Desktop", "Developer", "Applications"] {
            assert!(
                roots.iter().any(|p| p.ends_with(name)),
                "missing seed {name} in {roots:?}"
            );
        }
        assert!(!roots.iter().any(|p| p == &home), "home itself is not a named seed");
        let _ = fs::remove_dir_all(&home);
    }
}
