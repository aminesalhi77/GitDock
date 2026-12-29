use std::path::Path;

/// Read-only snapshot of launchers on this machine. Never executes probed binaries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostProfile {
    /// Preferred Godot argv0 (`godot`, `godot4`, `godot-4`) or `flatpak` when only Flatpak is present.
    pub godot: Option<String>,
    pub cargo: bool,
    pub rustc: bool,
    pub python3: bool,
    pub uv: bool,
    pub poetry: bool,
    pub node: bool,
    pub npm: bool,
    pub pnpm: bool,
    pub bun: bool,
    pub go: bool,
    pub docker: bool,
    pub podman: bool,
}

const GODOT_FLATPAK_ID: &str = "org.godotengine.Godot";

impl HostProfile {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn with_godot(bin: &str) -> Self {
        Self {
            godot: Some(bin.to_string()),
            ..Self::empty()
        }
    }

    /// Presence checks against `PATH` and Flatpak install dirs. No process spawn.
    pub fn detect() -> Self {
        Self {
            godot: detect_godot(),
            cargo: bin_on_path("cargo"),
            rustc: bin_on_path("rustc"),
            python3: bin_on_path("python3") || bin_on_path("python"),
            uv: bin_on_path("uv"),
            poetry: bin_on_path("poetry"),
            node: bin_on_path("node"),
            npm: bin_on_path("npm"),
            pnpm: bin_on_path("pnpm"),
            bun: bin_on_path("bun"),
            go: bin_on_path("go"),
            docker: bin_on_path("docker"),
            podman: bin_on_path("podman"),
        }
    }

    pub fn has_godot(&self) -> bool {
        self.godot.is_some()
    }

    pub fn godot_argv(&self) -> Vec<String> {
        match self.godot.as_deref() {
            Some("flatpak") => vec![
                "flatpak".into(),
                "run".into(),
                GODOT_FLATPAK_ID.into(),
            ],
            Some(bin) => vec![bin.to_string()],
            None => Vec::new(),
        }
    }
}

fn detect_godot() -> Option<String> {
    for name in ["godot", "godot4", "godot-4"] {
        if bin_on_path(name) {
            return Some(name.to_string());
        }
    }
    if flatpak_app_installed(GODOT_FLATPAK_ID) && bin_on_path("flatpak") {
        return Some("flatpak".into());
    }
    None
}

fn flatpak_app_installed(id: &str) -> bool {
    if let Some(home) = crate::paths::home_dir() {
        if home
            .join(".local")
            .join("share")
            .join("flatpak")
            .join("app")
            .join(id)
            .is_dir()
        {
            return true;
        }
    }
    Path::new("/var/lib/flatpak/app").join(id).is_dir()
}

fn bin_on_path(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.contains('/') || name.contains('\\') {
        return Path::new(name).is_file();
    }
    let Ok(path) = std::env::var("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path) {
        if candidate_in_dir(&dir, name) {
            return true;
        }
    }
    false
}

fn candidate_in_dir(dir: &Path, name: &str) -> bool {
    #[cfg(windows)]
    {
        if dir.join(name).is_file() {
            return true;
        }
        for ext in ["exe", "bat", "cmd"] {
            if dir.join(format!("{name}.{ext}")).is_file() {
                return true;
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        dir.join(name).is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_has_no_godot() {
        let h = HostProfile::empty();
        assert!(!h.has_godot());
        assert!(h.godot_argv().is_empty());
    }

    #[test]
    fn with_godot_prefers_named_bin() {
        let h = HostProfile::with_godot("godot4");
        assert_eq!(h.godot_argv(), vec!["godot4".to_string()]);
    }
}
