use std::path::{Path, PathBuf};

use crate::host::HostProfile;
use crate::tool::{Citation, LaunchMode, RunIntent};

/// Deterministic launch plan for a checkout. Single argv; never guessed from an LLM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub command: String,
    pub mode: LaunchMode,
    pub intent: RunIntent,
    pub caveat: Option<String>,
    pub citations: Vec<Citation>,
}

impl LaunchPlan {
    pub fn inspect(intent: RunIntent, caveat: impl Into<String>) -> Self {
        Self {
            command: String::new(),
            mode: LaunchMode::Gui,
            intent,
            caveat: Some(caveat.into()),
            citations: Vec::new(),
        }
    }

    pub fn launch(command: String, mode: LaunchMode, intent: RunIntent) -> Self {
        Self {
            command,
            mode,
            intent,
            caveat: None,
            citations: Vec::new(),
        }
    }

    pub fn cite(mut self, kind: &str, path: Option<String>, note: impl Into<String>) -> Self {
        self.citations.push(Citation {
            kind: kind.into(),
            path,
            note: note.into(),
        });
        self
    }

    pub fn with_caveat(mut self, caveat: impl Into<String>) -> Self {
        self.caveat = Some(caveat.into());
        self
    }
}

/// Facts gathered by the read-only scanner (root + bounded nested probe).
#[derive(Debug, Clone, Default)]
pub struct RepoFacts {
    pub root: PathBuf,
    pub godot_project: Option<PathBuf>,
    pub cargo_workspace: bool,
    pub cargo_package: bool,
    pub cargo_default_run: bool,
    pub npm_dev: bool,
    pub npm_start: bool,
    pub npm_bin: Option<String>,
    pub py_scripts: Vec<String>,
    pub has_go: bool,
    pub go_cmd: Option<String>,
    pub has_main_py: bool,
    pub has_readme: bool,
    pub node_modules: bool,
    pub npm_framework: Option<String>,
    pub npm_dir: Option<PathBuf>,
    pub has_docker: bool,
    pub has_makefile: bool,
}

pub fn plan_manifest(facts: &RepoFacts, host: &HostProfile) -> LaunchPlan {
    if let Some(plan) = plan_godot(facts, host) {
        return plan;
    }
    if let Some(plan) = plan_go(facts, host) {
        return plan;
    }
    if let Some(plan) = plan_cargo(facts, host) {
        return plan;
    }
    if let Some(plan) = plan_node(facts, host) {
        return plan;
    }
    if let Some(plan) = plan_python(facts, host) {
        return plan;
    }
    if facts.has_readme {
        return LaunchPlan::inspect(RunIntent::DocsOnly, "Docs-only repository")
            .cite("readme", Some("README.md".into()), "README present; no runnable manifest");
    }
    LaunchPlan::inspect(
        RunIntent::Unknown,
        "Inspect this repository — no single default command",
    )
}

fn plan_godot(facts: &RepoFacts, host: &HostProfile) -> Option<LaunchPlan> {
    let godot_file = facts.godot_project.as_ref()?;
    let project_dir = godot_file.parent().unwrap_or(Path::new("."));
    let rel = rel_cwd(&facts.root, project_dir);
    let path_arg = if rel.is_empty() { ".".to_string() } else { rel };
    let caveat = godot_caveat(godot_file);
    let cite_path = Some(if path_arg == "." {
        "project.godot".into()
    } else {
        format!("{path_arg}/project.godot")
    });
    if !host.has_godot() {
        return Some(
            LaunchPlan::inspect(RunIntent::GuiGame, caveat)
                .cite("file", cite_path, "Godot project; engine not on PATH"),
        );
    }
    let mut parts = host.godot_argv();
    parts.push("--path".into());
    parts.push(path_arg);
    let command = join_argv(&parts);
    Some(
        LaunchPlan::launch(command, LaunchMode::Gui, RunIntent::GuiGame)
            .cite("file", cite_path, "Godot project")
            .cite("host", None, "Godot binary present on PATH or Flatpak"),
    )
}

fn godot_caveat(project: &Path) -> String {
    let ver = std::fs::read_to_string(project)
        .ok()
        .and_then(|t| {
            t.lines().take(40).find_map(|l| {
                let l = l.trim();
                l.strip_prefix("config_version")
                    .map(|r| r.trim().trim_start_matches('=').trim().to_string())
            })
        });
    match ver.as_deref() {
        Some("5") => "Godot 4 project — install Godot to run".into(),
        Some("4") => "Godot 3 project — install Godot to run".into(),
        _ => "Godot project — install Godot to run".into(),
    }
}

fn plan_cargo(facts: &RepoFacts, host: &HostProfile) -> Option<LaunchPlan> {
    if !facts.cargo_workspace && !facts.cargo_package {
        return None;
    }
    if facts.cargo_workspace && !facts.cargo_default_run {
        return Some(
            LaunchPlan::inspect(RunIntent::Inspect, "Cargo workspace — no default-run")
                .cite("manifest", Some("Cargo.toml".into()), "[workspace] without default-run"),
        );
    }
    if !host.cargo {
        return Some(
            LaunchPlan::inspect(RunIntent::Inspect, "Rust project — install Cargo to run")
                .cite("manifest", Some("Cargo.toml".into()), "Cargo package")
                .cite("host", None, "cargo not on PATH"),
        );
    }
    Some(
        LaunchPlan::launch("cargo run".into(), LaunchMode::Terminal, RunIntent::Cli)
            .cite("manifest", Some("Cargo.toml".into()), "Cargo package"),
    )
}

fn plan_node(facts: &RepoFacts, host: &HostProfile) -> Option<LaunchPlan> {
    if let Some(bin) = facts.npm_bin.as_deref().filter(|s| !s.is_empty()) {
        let cmd = if host.node {
            format!("node {bin}")
        } else {
            return Some(LaunchPlan::inspect(
                RunIntent::Cli,
                "Node project — install Node.js to run",
            ));
        };
        return Some(
            LaunchPlan::launch(cmd, LaunchMode::Terminal, RunIntent::Cli)
                .cite("manifest", Some("package.json".into()), "bin"),
        );
    }
    if facts.npm_start {
        if !host.npm && !host.node {
            return Some(
                LaunchPlan::inspect(RunIntent::DevServer, "Node project — install npm to run")
                    .cite("manifest", Some("package.json".into()), "scripts.start"),
            );
        }
        let mut plan =
            LaunchPlan::launch("npm start".into(), LaunchMode::Terminal, RunIntent::DevServer)
                .cite("manifest", Some("package.json".into()), "scripts.start");
        if !facts.node_modules {
            plan = plan.with_caveat("Run npm install first");
        }
        return Some(plan);
    }
    if facts.npm_dev {
        if !host.npm && !host.pnpm && !host.bun {
            return Some(
                LaunchPlan::inspect(
                    RunIntent::DevServer,
                    "Web app — install npm to run the dev server",
                )
                .cite("manifest", Some("package.json".into()), "scripts.dev"),
            );
        }
        let cmd = if host.npm {
            "npm run dev"
        } else if host.pnpm {
            "pnpm dev"
        } else {
            "bun run dev"
        };
        let mut plan = LaunchPlan::launch(cmd.into(), LaunchMode::Terminal, RunIntent::DevServer)
            .cite("manifest", Some("package.json".into()), "scripts.dev");
        if !facts.node_modules {
            plan = plan.with_caveat("Run npm install first");
        }
        return Some(plan);
    }
    None
}

fn plan_go(facts: &RepoFacts, host: &HostProfile) -> Option<LaunchPlan> {
    if !facts.has_go {
        return None;
    }
    let (target, cite_path, note) = if let Some(cmd) = facts.go_cmd.as_deref().filter(|s| !s.is_empty()) {
        (
            format!("./{cmd}"),
            format!("{cmd}/main.go"),
            format!("Go cmd {cmd}"),
        )
    } else {
        (".".into(), "go.mod".into(), "Go module".into())
    };
    if !host.go {
        return Some(
            LaunchPlan::inspect(RunIntent::Cli, "Go project — install Go to run")
                .cite("manifest", Some(cite_path), note),
        );
    }
    Some(
        LaunchPlan::launch(
            format!("go run {target}"),
            LaunchMode::Terminal,
            RunIntent::Cli,
        )
        .cite("manifest", Some(cite_path), note),
    )
}

fn plan_python(facts: &RepoFacts, host: &HostProfile) -> Option<LaunchPlan> {
    if let Some(script) = facts.py_scripts.first() {
        let cmd = if host.uv {
            format!("uv run {script}")
        } else if host.poetry {
            format!("poetry run {script}")
        } else if host.python3 {
            return Some(LaunchPlan::inspect(
                RunIntent::Cli,
                format!("Python CLI `{script}` — install uv or poetry, or install the package"),
            ));
        } else {
            return Some(LaunchPlan::inspect(
                RunIntent::Cli,
                "Python project — install Python to run",
            ));
        };
        return Some(
            LaunchPlan::launch(cmd, LaunchMode::Terminal, RunIntent::Cli)
                .cite("manifest", Some("pyproject.toml".into()), format!("[project.scripts] {script}")),
        );
    }
    if facts.has_main_py {
        let py = if cfg!(windows) { "python" } else { "python3" };
        if !host.python3 {
            return Some(
                LaunchPlan::inspect(RunIntent::Cli, "Python project — install Python to run")
                    .cite("file", Some("main.py".into()), "Python entry"),
            );
        }
        return Some(
            LaunchPlan::launch(format!("{py} main.py"), LaunchMode::Terminal, RunIntent::Cli)
                .cite("file", Some("main.py".into()), "Python entry"),
        );
    }
    None
}

fn rel_cwd(root: &Path, dir: &Path) -> String {
    dir.strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default()
}

fn join_argv(parts: &[String]) -> String {
    parts
        .iter()
        .map(|p| {
            if p.chars().any(|c| c.is_whitespace()) {
                format!("\"{}\"", p.replace('"', "\\\""))
            } else {
                p.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn parse_cargo_flags(text: &str) -> (bool, bool, bool) {
    let mut workspace = false;
    let mut package = false;
    let mut default_run = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            continue;
        }
        if t == "[workspace]" || t.starts_with("[workspace.") {
            workspace = true;
        }
        if t == "[package]" || t.starts_with("[package.") {
            package = true;
        }
        if t.starts_with("default-run") {
            default_run = true;
        }
    }
    (workspace, package, default_run)
}

pub fn parse_pyproject_scripts(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_scripts = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_scripts = t == "[project.scripts]" || t == "[tool.poetry.scripts]";
            continue;
        }
        if !in_scripts || t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((name, _)) = t.split_once('=') {
            let name = name.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() {
                out.push(name.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> RepoFacts {
        RepoFacts {
            root: PathBuf::from("/tmp/repo"),
            ..RepoFacts::default()
        }
    }

    #[test]
    fn nested_godot_without_engine_is_inspect() {
        let mut f = facts();
        f.godot_project = Some(PathBuf::from("/tmp/repo/game/project.godot"));
        f.has_readme = true;
        let p = plan_manifest(&f, &HostProfile::empty());
        assert_eq!(p.intent, RunIntent::GuiGame);
        assert!(p.command.is_empty());
        assert!(p.caveat.as_deref().unwrap_or("").contains("install Godot"));
    }

    #[test]
    fn nested_godot_with_engine_launches() {
        let mut f = facts();
        f.godot_project = Some(PathBuf::from("/tmp/repo/game/project.godot"));
        let p = plan_manifest(&f, &HostProfile::with_godot("godot"));
        assert_eq!(p.intent, RunIntent::GuiGame);
        assert_eq!(p.command, "godot --path game");
        assert_eq!(p.mode, LaunchMode::Gui);
    }

    #[test]
    fn root_godot_path_dot() {
        let mut f = facts();
        f.godot_project = Some(PathBuf::from("/tmp/repo/project.godot"));
        let p = plan_manifest(&f, &HostProfile::with_godot("godot4"));
        assert_eq!(p.command, "godot4 --path .");
    }

    #[test]
    fn cargo_workspace_no_default_run_inspects() {
        let mut f = facts();
        f.cargo_workspace = true;
        f.cargo_package = false;
        f.cargo_default_run = false;
        f.has_readme = true;
        let mut host = HostProfile::empty();
        host.cargo = true;
        let p = plan_manifest(&f, &host);
        assert_eq!(p.intent, RunIntent::Inspect);
        assert!(p.command.is_empty());
        assert!(p.caveat.as_deref().unwrap_or("").contains("default-run"));
    }

    #[test]
    fn web_app_scripts_dev() {
        let mut f = facts();
        f.npm_dev = true;
        let mut host = HostProfile::empty();
        host.npm = true;
        host.node = true;
        let p = plan_manifest(&f, &host);
        assert_eq!(p.intent, RunIntent::DevServer);
        assert_eq!(p.command, "npm run dev");
    }

    #[test]
    fn python_pyproject_scripts_uv() {
        let mut f = facts();
        f.py_scripts = vec!["chop".into()];
        let mut host = HostProfile::empty();
        host.uv = true;
        host.python3 = true;
        let p = plan_manifest(&f, &host);
        assert_eq!(p.intent, RunIntent::Cli);
        assert_eq!(p.command, "uv run chop");
    }

    #[test]
    fn docs_only_repo() {
        let mut f = facts();
        f.has_readme = true;
        let p = plan_manifest(&f, &HostProfile::empty());
        assert_eq!(p.intent, RunIntent::DocsOnly);
        assert!(p.command.is_empty());
        assert_eq!(p.caveat.as_deref(), Some("Docs-only repository"));
    }

    #[test]
    fn parse_cargo_workspace() {
        let (w, p, d) = parse_cargo_flags("[workspace]\nmembers = [\"a\"]\n");
        assert!(w && !p && !d);
        let (w2, p2, d2) = parse_cargo_flags("[package]\nname=\"x\"\ndefault-run = \"x\"\n");
        assert!(!w2 && p2 && d2);
    }

    #[test]
    fn parse_py_scripts() {
        let s = parse_pyproject_scripts("[project]\nname=\"x\"\n[project.scripts]\nchop = \"pkg:main\"\nfoo = \"pkg:foo\"\n[tool.setuptools]\n");
        assert_eq!(s, vec!["chop".to_string(), "foo".to_string()]);
    }

    #[test]
    fn go_cmd_package_runs_subdir() {
        let mut f = facts();
        f.has_go = true;
        f.go_cmd = Some("cmd/nuclei".into());
        let mut host = HostProfile::empty();
        host.go = true;
        let p = plan_manifest(&f, &host);
        assert_eq!(p.intent, RunIntent::Cli);
        assert_eq!(p.command, "go run ./cmd/nuclei");
    }

    #[test]
    fn go_without_runtime_inspects() {
        let mut f = facts();
        f.has_go = true;
        f.go_cmd = Some("cmd/ffuf".into());
        let p = plan_manifest(&f, &HostProfile::empty());
        assert!(p.command.is_empty());
        assert_eq!(p.intent, RunIntent::Cli);
        assert!(p.caveat.as_deref().unwrap_or("").contains("install Go"));
    }

    #[test]
    fn npm_dev_without_node_modules_keeps_command() {
        let mut f = facts();
        f.npm_dev = true;
        f.node_modules = false;
        let mut host = HostProfile::empty();
        host.npm = true;
        host.node = true;
        let p = plan_manifest(&f, &host);
        assert_eq!(p.command, "npm run dev");
        assert_eq!(p.intent, RunIntent::DevServer);
        assert_eq!(p.caveat.as_deref(), Some("Run npm install first"));
    }
}
