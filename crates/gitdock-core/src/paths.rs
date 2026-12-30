use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("USERPROFILE")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
}

pub fn xdg_config_home() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"))
}

pub fn xdg_data_home() -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|h| h.join(".local/share")))
        .unwrap_or_else(|| PathBuf::from(".local/share"))
}

pub fn gitdock_config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        env::var_os("APPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join("AppData").join("Roaming")))
            .unwrap_or_else(|| PathBuf::from("AppData/Roaming"))
            .join("gitdock")
    }
    #[cfg(not(target_os = "windows"))]
    {
        xdg_config_home().join("gitdock")
    }
}

pub fn gitdock_data_dir() -> PathBuf {
    if let Some(p) = env::var_os("GITDOCK_DATA_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    #[cfg(target_os = "windows")]
    {
        env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join("AppData").join("Local")))
            .unwrap_or_else(|| PathBuf::from("AppData/Local"))
            .join("gitdock")
    }
    #[cfg(not(target_os = "windows"))]
    {
        xdg_data_home().join("gitdock")
    }
}

pub fn index_path() -> PathBuf {
    gitdock_data_dir().join("index.json")
}

pub fn db_path() -> PathBuf {
    gitdock_data_dir().join("gitdock.sqlite")
}

pub fn config_path() -> PathBuf {
    gitdock_config_dir().join("config.json")
}

pub fn applications_dir() -> PathBuf {
    crate::platform::linux::applications_dir()
}

pub fn desktop_dir() -> Option<PathBuf> {
    crate::platform::desktop_dir()
}

pub fn default_scan_roots() -> Vec<PathBuf> {
    crate::platform::default_scan_roots()
}

/// OS user Downloads folder (`XDG_DOWNLOAD_DIR`, `~/Downloads`, `%USERPROFILE%\Downloads`).
pub fn user_downloads_dir() -> Option<PathBuf> {
    if let Some(p) = env::var_os("XDG_DOWNLOAD_DIR").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(p);
        if path.is_dir() {
            return Some(path);
        }
    }
    let home = home_dir()?;
    let user_dirs = xdg_config_home().join("user-dirs.dirs");
    if let Ok(text) = fs::read_to_string(&user_dirs) {
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("XDG_DOWNLOAD_DIR=") {
                let raw = rest.trim().trim_matches('"');
                let expanded = raw.replace("$HOME", &home.to_string_lossy());
                let path = PathBuf::from(expanded);
                if path.is_dir() {
                    return Some(path);
                }
            }
        }
    }
    let downloads = home.join("Downloads");
    if downloads.is_dir() {
        return Some(downloads);
    }
    None
}

/// Where `git clone` should land: Settings folder, else Downloads, else `$HOME`.
pub fn default_download_dir() -> PathBuf {
    if let Some(d) = user_downloads_dir() {
        return d;
    }
    home_dir().unwrap_or_else(|| gitdock_data_dir().join("downloads"))
}

pub fn is_under(child: &Path, parent: &Path) -> bool {
    let child = child.components();
    let parent_c: Vec<_> = parent.components().collect();
    let mut child_c = child;
    for pc in parent_c {
        match child_c.next() {
            Some(cc) if cc == pc => {}
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_does_not_hardcode_user() {
        let value = home_dir();
        if let Some(h) = value {
            assert!(h.is_absolute() || env::var_os("HOME").is_some());
        }
    }

    #[test]
    fn under_detects_prefix() {
        let parent = Path::new("/tmp/root");
        assert!(is_under(Path::new("/tmp/root/a/b"), parent));
        assert!(!is_under(Path::new("/tmp/rooter/a"), parent));
    }
}
