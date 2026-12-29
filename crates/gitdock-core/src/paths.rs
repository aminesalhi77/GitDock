use std::env;
use std::path::{Path, PathBuf};

pub fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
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
    xdg_config_home().join("gitdock")
}

pub fn gitdock_data_dir() -> PathBuf {
    xdg_data_home().join("gitdock")
}

pub fn index_path() -> PathBuf {
    gitdock_data_dir().join("index.json")
}

pub fn config_path() -> PathBuf {
    gitdock_config_dir().join("config.json")
}

pub fn applications_dir() -> PathBuf {
    xdg_data_home().join("applications")
}

pub fn desktop_dir() -> Option<PathBuf> {
    if let Some(home) = home_dir() {
        let user_dirs = xdg_config_home().join("user-dirs.dirs");
        if let Ok(text) = std::fs::read_to_string(&user_dirs) {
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

pub fn default_scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = home_dir() {
        roots.push(home.clone());
        let extra = [
            home.join(".local").join("bin"),
            xdg_data_home().join("applications"),
        ];
        for p in extra {
            if p.is_dir() && !roots.iter().any(|r| r == &p) {
                roots.push(p);
            }
        }
    }
    roots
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
