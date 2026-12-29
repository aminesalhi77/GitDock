use crate::host::HostProfile;
use crate::plan::{LaunchPlan, RepoFacts};
use crate::tool::{HostNeed, RunIntent};

/// `ready` | `missing-runtime` | `inspect`
pub fn status_of(
    command: &str,
    intent: RunIntent,
    needs: &[HostNeed],
    caveat: Option<&str>,
) -> String {
    if needs.iter().any(|n| !n.found) {
        return "missing-runtime".into();
    }
    if let Some(c) = caveat {
        let l = c.to_ascii_lowercase();
        if l.contains("npm install")
            || l.contains("install godot")
            || l.contains("install cargo")
            || l.contains("install go")
            || l.contains("install node")
            || l.contains("install python")
            || l.contains("install npm")
        {
            return "missing-runtime".into();
        }
    }
    if (intent == RunIntent::DocsOnly
        || intent == RunIntent::Inspect
        || intent == RunIntent::Unknown)
        && command.trim().is_empty()
    {
        return "inspect".into();
    }
    if command.trim().is_empty() {
        "inspect".into()
    } else {
        "ready".into()
    }
}

pub fn role_of(facts: &RepoFacts, intent: RunIntent) -> String {
    match intent {
        RunIntent::GuiGame => "game".into(),
        RunIntent::DevServer => "web".into(),
        RunIntent::DocsOnly => "docs".into(),
        RunIntent::Cli | RunIntent::OpenProject => {
            if facts.cargo_workspace && !facts.cargo_default_run && !facts.cargo_package {
                "library".into()
            } else if facts.npm_dev || facts.npm_framework.is_some() {
                "web".into()
            } else if intent == RunIntent::OpenProject {
                "gui".into()
            } else {
                "cli".into()
            }
        }
        RunIntent::Inspect | RunIntent::Unknown => {
            if facts.cargo_workspace && !facts.cargo_default_run && !facts.cargo_package {
                "library".into()
            } else if facts.has_readme && !facts.has_go && !facts.cargo_package && !facts.npm_dev {
                "docs".into()
            } else {
                "cli".into()
            }
        }
    }
}

pub fn host_needs(facts: &RepoFacts, host: &HostProfile) -> Vec<HostNeed> {
    let mut out = Vec::new();
    if facts.godot_project.is_some() {
        out.push(HostNeed {
            name: "Godot".into(),
            found: host.has_godot(),
        });
    }
    if facts.cargo_package || facts.cargo_workspace {
        out.push(HostNeed {
            name: "Cargo".into(),
            found: host.cargo,
        });
    }
    if facts.has_go {
        out.push(HostNeed {
            name: "Go".into(),
            found: host.go,
        });
    }
    if facts.npm_dev || facts.npm_start || facts.npm_bin.is_some() {
        out.push(HostNeed {
            name: "Node/npm".into(),
            found: host.npm || host.node || host.pnpm || host.bun,
        });
        if facts.npm_dev || facts.npm_start {
            out.push(HostNeed {
                name: "node_modules".into(),
                found: facts.node_modules,
            });
        }
    }
    if !facts.py_scripts.is_empty() || facts.has_main_py {
        out.push(HostNeed {
            name: "Python".into(),
            found: host.python3 || host.uv || host.poetry,
        });
    }
    out
}

pub fn entry_path(facts: &RepoFacts) -> Option<String> {
    if let Some(g) = &facts.godot_project {
        return Some(rel_to_root(facts, g));
    }
    if let Some(c) = &facts.go_cmd {
        return Some(format!("{c}/main.go"));
    }
    if let Some(bin) = &facts.npm_bin {
        return Some(bin.clone());
    }
    if let Some(dir) = &facts.npm_dir {
        let rel = rel_to_root(facts, dir);
        if rel.is_empty() || rel == "." {
            return Some("package.json".into());
        }
        return Some(format!("{rel}/package.json"));
    }
    if facts.npm_dev || facts.npm_start {
        return Some("package.json".into());
    }
    if let Some(s) = facts.py_scripts.first() {
        return Some(s.clone());
    }
    if facts.has_main_py {
        return Some("main.py".into());
    }
    if facts.cargo_package || facts.cargo_workspace {
        return Some("Cargo.toml".into());
    }
    if facts.has_go {
        return Some("go.mod".into());
    }
    None
}

fn rel_to_root(facts: &RepoFacts, p: &std::path::Path) -> String {
    p.strip_prefix(&facts.root)
        .map(|x| x.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|| p.to_string_lossy().replace('\\', "/"))
}

/// Deterministic one-line summary when README/manifest prose is missing or garbage.
pub fn factual_summary(facts: &RepoFacts, name: &str) -> String {
    if facts.godot_project.is_some() {
        let p = entry_path(facts).unwrap_or_else(|| "project.godot".into());
        return format!("Godot 4 game · {p}");
    }
    if let Some(cmd) = &facts.go_cmd {
        return format!("Go CLI project · {cmd}");
    }
    if facts.has_go {
        return format!("Go CLI project · {name}");
    }
    if let Some(fw) = &facts.npm_framework {
        return format!("Web app · {fw}");
    }
    if facts.npm_dev {
        return "Web app · npm run dev".into();
    }
    if facts.npm_start {
        return "Web app · npm start".into();
    }
    if facts.cargo_workspace && !facts.cargo_default_run && !facts.cargo_package {
        return "Rust workspace · no default-run".into();
    }
    if facts.cargo_package {
        return format!("Rust CLI · {name}");
    }
    if let Some(s) = facts.py_scripts.first() {
        return format!("Python CLI · {s}");
    }
    if facts.has_main_py {
        return "Python CLI · main.py".into();
    }
    if facts.has_docker {
        return format!("Containerized project · {name}");
    }
    if facts.has_makefile {
        return format!("Make-based project · {name}");
    }
    if facts.has_readme {
        return format!("Docs-only repository · {name}");
    }
    format!("{name} · local tool")
}

pub fn final_description(raw: Option<String>, facts: &RepoFacts, name: &str) -> String {
    if let Some(s) = raw.as_deref().and_then(crate::scan::sanitize_prose) {
        return s;
    }
    factual_summary(facts, name)
}

pub fn annotate(
    facts: &RepoFacts,
    host: &HostProfile,
    plan: &LaunchPlan,
    raw_desc: Option<String>,
    name: &str,
) -> PlanMeta {
    let needs = host_needs(facts, host);
    let status = status_of(&plan.command, plan.intent, &needs, plan.caveat.as_deref());
    PlanMeta {
        description: final_description(raw_desc, facts, name),
        role: role_of(facts, plan.intent),
        framework: facts.npm_framework.clone(),
        entry_path: entry_path(facts),
        plan_status: status,
        host_needs: needs,
        working_dir: facts.npm_dir.as_ref().and_then(|d| {
            if d == &facts.root {
                None
            } else {
                Some(d.to_string_lossy().into_owned())
            }
        }),
    }
}

#[derive(Debug, Clone)]
pub struct PlanMeta {
    pub description: String,
    pub role: String,
    pub framework: Option<String>,
    pub entry_path: Option<String>,
    pub plan_status: String,
    pub host_needs: Vec<HostNeed>,
    pub working_dir: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn go_cli_summary() {
        let f = RepoFacts {
            root: PathBuf::from("/tmp/nuclei"),
            has_go: true,
            go_cmd: Some("cmd/nuclei".into()),
            ..RepoFacts::default()
        };
        assert_eq!(factual_summary(&f, "nuclei"), "Go CLI project · cmd/nuclei");
    }

    #[test]
    fn missing_godot_is_missing_runtime() {
        let needs = vec![HostNeed {
            name: "Godot".into(),
            found: false,
        }];
        assert_eq!(
            status_of(
                "",
                RunIntent::GuiGame,
                &needs,
                Some("Godot 4 project — install Godot to run")
            ),
            "missing-runtime"
        );
    }

    #[test]
    fn cargo_workspace_is_inspect() {
        let needs = vec![HostNeed {
            name: "Cargo".into(),
            found: true,
        }];
        assert_eq!(
            status_of("", RunIntent::Inspect, &needs, Some("Cargo workspace — no default-run")),
            "inspect"
        );
    }

    #[test]
    fn npm_without_modules_is_missing_runtime() {
        let needs = vec![
            HostNeed {
                name: "Node/npm".into(),
                found: true,
            },
            HostNeed {
                name: "node_modules".into(),
                found: false,
            },
        ];
        assert_eq!(
            status_of(
                "npm run dev",
                RunIntent::DevServer,
                &needs,
                Some("Run npm install first")
            ),
            "missing-runtime"
        );
    }

    #[test]
    fn sanitize_rejects_empty_link_leftovers() {
        assert!(crate::scan::sanitize_prose("[] (").is_none());
        assert!(crate::scan::sanitize_prose("[] (https://x)").is_none());
        let ok = crate::scan::sanitize_prose(
            "CyberChef is a simple, intuitive web app for carrying out operations.",
        )
        .expect("prose");
        assert!(!ok.contains("[]"));
        assert!(!ok.contains("]("));
    }
}
