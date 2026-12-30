//! Unit tests for scan.rs (kept in a sibling file to keep scan.rs readable).

use super::*;
use std::fs;

#[test]
fn exclude_node_modules_and_git_objects() {
    assert!(is_excluded_path(Path::new(
        "/home/me/proj/node_modules/leftpad/index.js"
    )));
    assert!(is_excluded_path(Path::new(
        "/home/me/proj/.git/objects/pack/foo"
    )));
    assert!(is_excluded_path(Path::new(
        "/home/me/.local/share/Trash/files/x"
    )));
    assert!(is_excluded_path(Path::new("/home/me/proj/vendor/serde/src/lib.rs")));
    assert!(is_excluded_path(Path::new(
        "/Users/me/Library/Caches/com.foo/tmp"
    )));
    assert!(is_excluded_path(Path::new(
        "C:/Users/me/AppData/Local/Temp/x"
    )));
    assert!(is_excluded_path(Path::new("/home/me/proj/.venv/bin/python")));
    assert!(is_excluded_path(Path::new("/home/me/proj/target/debug/foo")));
    assert!(is_excluded_path(Path::new("/home/me/proj/dist/bundle.js")));
    assert!(is_excluded_path(Path::new("/home/me/proj/.next/cache")));
    assert!(is_excluded_path(Path::new("/home/me/.cargo/registry/src/x")));
    assert!(is_excluded_path(Path::new("/home/me/.rustup/toolchains/x")));
    assert!(is_excluded_path(Path::new("/home/me/proj/.godot/shader_cache")));
    assert!(!is_excluded_path(Path::new("/home/me/proj/src/main.rs")));
}

#[test]
fn skip_hidden_except_allowed_local_bin() {
    let home = Path::new("/home/me");
    let allowed = [home.join(".local").join("bin")];
    assert!(should_skip_dir(&home.join(".cache"), home, &allowed));
    assert!(!should_skip_dir(&home.join(".local"), home, &allowed));
    assert!(!should_skip_dir(
        &home.join(".local").join("bin"),
        home,
        &allowed
    ));
    assert!(should_skip_dir(&home.join(".npm"), home, &allowed));
    assert!(!should_descend(
        &home.join(".local"),
        &home.join(".local").join("share"),
        home,
        &allowed,
        Some(home),
    ));
    assert!(should_descend(
        &home.join(".local"),
        &home.join(".local").join("bin"),
        home,
        &allowed,
        Some(home),
    ));
    assert!(!should_descend(
        home,
        &home.join("Pictures"),
        home,
        &allowed,
        Some(home),
    ));
}

#[test]
fn skips_media_dirs_and_finds_documents_github() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-scan-home-{nanos}"));
    fs::create_dir_all(home.join("Pictures").join("album")).unwrap();
    fs::write(
        home.join("Pictures").join("album").join("photo.png"),
        b"img",
    )
    .unwrap();
    fs::create_dir_all(home.join("Documents").join("GitHub").join("hello").join(".git")).unwrap();
    fs::write(
        home.join("Documents")
            .join("GitHub")
            .join("hello")
            .join(".git")
            .join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
    )
    .unwrap();
    // Documents/GitHub is a named seed (full depth). $HOME stays a shallow
    // probe so Pictures is pruned instead of crawled.
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Documents"), home.clone()],
        include_unknown_executables: false,
        home: Some(home.clone()),
        ..ScanOptions::default()
    });
    assert!(
        tools.iter().any(|t| t.github_repo.as_deref() == Some("hello")),
        "expected Documents/GitHub clone, got {tools:?}"
    );
    assert!(
        tools.iter().all(|t| !t.path.contains("Pictures")),
        "must not index Pictures"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn github_only_scan_tracks_git_and_skips_other_local() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-ghonly-{nanos}"));
    fs::create_dir_all(home.join("Projects").join("hello").join(".git")).unwrap();
    fs::write(
        home.join("Projects")
            .join("hello")
            .join(".git")
            .join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
    )
    .unwrap();
    fs::create_dir_all(home.join("Projects").join("gitlab").join(".git")).unwrap();
    fs::write(
        home.join("Projects")
            .join("gitlab")
            .join(".git")
            .join("config"),
        "[remote \"origin\"]\n\turl = https://gitlab.com/acme/other.git\n",
    )
    .unwrap();
    fs::create_dir_all(home.join("Downloads")).unwrap();
    fs::write(home.join("Downloads").join("Bare.AppImage"), b"stub").unwrap();
    let gh_only = scan(&ScanOptions {
        roots: vec![home.join("Projects"), home.join("Downloads")],
        ..ScanOptions::default()
    });
    assert!(
        gh_only.iter().any(|t| t.github_repo.as_deref() == Some("hello")),
        "expected GitHub .git clone, got {gh_only:?}"
    );
    assert!(
        gh_only.iter().all(|t| t.github_repo.as_deref() != Some("other")),
        "gitlab origin must be skipped by default"
    );
    assert!(
        gh_only.iter().all(|t| t.kind != ToolKind::Appimage),
        "bare AppImage must be skipped when GitHub-only"
    );
    let with_extras = scan(&ScanOptions {
        roots: vec![home.join("Projects"), home.join("Downloads")],
        include_other_git: true,
        include_local_apps: true,
        github_only: true,
        ..ScanOptions::default()
    });
    assert!(with_extras.iter().any(|t| t.path.contains("gitlab")));
    assert!(with_extras.iter().any(|t| t.kind == ToolKind::Appimage));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn finds_github_repo_outside_named_project_folders() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-unlisted-{nanos}"));
    fs::create_dir_all(home.join("mytool")).unwrap();
    fs::write(
        home.join("mytool").join("Cargo.toml"),
        "[package]\nname = \"mytool\"\nrepository = \"https://github.com/acme/mytool\"\n",
    )
    .unwrap();
    fs::create_dir_all(home.join("company").join("cli").join(".git")).unwrap();
    fs::write(
        home.join("company").join("cli").join(".git").join("config"),
        "[remote \"origin\"]\n\turl = git@github.com:acme/cli.git\n",
    )
    .unwrap();
    let allowed: [PathBuf; 0] = [];
    assert!(should_descend(
        &home,
        &home.join("mytool"),
        &home,
        &allowed,
        Some(home.as_path()),
    ));
    assert!(should_descend(
        &home,
        &home.join("company"),
        &home,
        &allowed,
        Some(home.as_path()),
    ));
    let tools = scan(&ScanOptions {
        roots: vec![home.clone()],
        home: Some(home.clone()),
        ..ScanOptions::default()
    });
    assert!(
        tools
            .iter()
            .any(|t| t.github_repo.as_deref() == Some("mytool")),
        "expected ~/mytool from Cargo.toml repository, got {tools:?}"
    );
    assert!(
        tools.iter().any(|t| t.github_repo.as_deref() == Some("cli")),
        "expected ~/company/cli git clone, got {tools:?}"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn icon_candidates_priority_and_fallback() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("gitdock-icon-{nanos}"));
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::write(dir.join("docs").join("logo.png"), b"docs").unwrap();
    fs::write(dir.join("assets").join("logo.png"), b"logo").unwrap();
    fs::write(dir.join("assets").join("icon.png"), b"icon").unwrap();
    let hit = resolve_repo_icon(&dir).expect("icon");
    assert!(hit.ends_with("icon.png"), "{hit:?}");
    assert!(hit.to_string_lossy().contains("assets"));
    assert!(icon_path_allowed(&hit, &dir));
    let empty = dir.join("empty");
    fs::create_dir_all(&empty).unwrap();
    assert!(resolve_repo_icon(&empty).is_none());
    let secret = dir.join(".ssh").join("id.png");
    fs::create_dir_all(secret.parent().unwrap()).unwrap();
    fs::write(&secret, b"no").unwrap();
    assert!(!icon_path_allowed(&secret, &dir));
    let slip = dir.join("assets").join("..").join("icon.png");
    assert!(!icon_path_allowed(&slip, &dir));
    let desk_dir = dir.join("desk");
    fs::create_dir_all(&desk_dir).unwrap();
    fs::write(desk_dir.join("mark.png"), b"png").unwrap();
    fs::write(
        desk_dir.join("app.desktop"),
        "[Desktop Entry]\nType=Application\nName=App\nExec=/bin/true\nIcon=mark\n",
    )
    .unwrap();
    let from_name = resolve_desktop_icon(&desk_dir.join("app.desktop"), "mark").expect("name");
    assert!(from_name.ends_with("mark.png"), "{from_name:?}");
    let from_repo = resolve_repo_icon(&desk_dir).expect("desktop fallback");
    assert!(from_repo.ends_with("mark.png"), "{from_repo:?}");
    assert!(resolve_desktop_icon(&desk_dir.join("app.desktop"), "../.ssh/id.png").is_none());
    let readme_dir = dir.join("readme-logo");
    fs::create_dir_all(readme_dir.join("static")).unwrap();
    fs::write(readme_dir.join("static").join("subfinder-logo.png"), b"logo").unwrap();
    let from_md = readme_logo(
        &readme_dir,
        "<h1><img src=\"static/subfinder-logo.png\"></h1>\n",
    )
    .expect("readme img");
    assert!(
        from_md.ends_with("subfinder-logo.png"),
        "{from_md:?}"
    );
    let named = named_logo_in_tree(&readme_dir).expect("named");
    assert!(named.ends_with("subfinder-logo.png"), "{named:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn preferred_github_ignores_noisy_readme_mentions() {
    let dir = Path::new("/home/me/Projects/hello");
    let one = vec![("acme".into(), "hello".into())];
    assert_eq!(
        preferred_github(dir, &one),
        Some(("acme".into(), "hello".into()))
    );
    let many = vec![
        ("other".into(), "leftpad".into()),
        ("acme".into(), "hello".into()),
        ("mirror".into(), "hello-fork".into()),
    ];
    assert_eq!(
        preferred_github(dir, &many),
        Some(("acme".into(), "hello".into()))
    );
    let noisy = vec![
        ("a".into(), "one".into()),
        ("b".into(), "two".into()),
    ];
    assert_eq!(preferred_github(dir, &noisy), None);
}

#[test]
fn launch_for_dir_skips_docs_and_random_python() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("gitdock-launch-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("README.md"), "# hello\n\nA tool.\n").unwrap();
    fs::write(dir.join("helper.py"), "#!/usr/bin/env python3\nprint('no')\n").unwrap();
    fs::write(dir.join("setup.py"), "#!/usr/bin/env python3\nprint('setup')\n").unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"hello\"\nrepository = \"https://github.com/acme/hello\"\n",
    )
    .unwrap();
    let mut info = DirInfo::default();
    info.scripts.push(dir.join("helper.py"));
    info.scripts.push(dir.join("setup.py"));
    info.has_manifest = true;
    info.has_readme = true;
    info.cargo_package = true;
    let mut claimed = HashSet::new();
    let mut host = HostProfile::empty();
    host.cargo = true;
    let plan = launch_for_dir(&dir, &info, &mut claimed, &host);
    let lower = plan.command.to_ascii_lowercase();
    assert!(
        !lower.contains("helper.py") && !lower.contains("setup.py") && !lower.contains("readme"),
        "random python/docs must not be Launch, got {}",
        plan.command
    );
    assert_eq!(plan.command, "cargo run");
    assert_eq!(plan.intent, RunIntent::Cli);
    assert!(is_junk_launch(&dir.join("README.md")));
    assert!(is_junk_launch(&dir.join("setup.py")));
    assert!(!is_entry_script(&dir.join("helper.py"), "hello"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn split_exec_strips_field_codes() {
    let a = split_exec(r#"/usr/bin/foo %F"#);
    assert_eq!(a, vec!["/usr/bin/foo".to_string()]);
    let b = split_exec(r#""/opt/My App/bin" --flag"#);
    assert_eq!(b, vec!["/opt/My App/bin".to_string(), "--flag".to_string()]);
    let c = split_exec(r#"/bin/echo 100%%"#);
    assert_eq!(c, vec!["/bin/echo".to_string(), "100%".to_string()]);
}

#[test]
fn truncate_words_does_not_panic_inside_ellipsis() {
    let mut s = "x".repeat(178);
    s.push('…');
    s.push_str(" and then more description text that exceeds the byte budget");
    let out = truncate_words(&s, 180);
    assert!(out.ends_with('…'), "{out}");
    assert!(std::str::from_utf8(out.as_bytes()).is_ok());
}

#[test]
fn first_paragraph_skips_conflict_html_and_badges() {
    let t = "<<<<<<< HEAD\n=======\n>>>>>>> x\n<h1 align=\"center\">no</h1>\n![logo](static/x.png)\n\nA modern native system monitor.\n";
    assert_eq!(
        first_paragraph(t).as_deref(),
        Some("A modern native system monitor.")
    );
}

#[test]
fn cyberchef_like_html_readme_is_prose() {
    let t = r#"<img src="images/cyberchef-128x128.png">
<div align="center">
<h1>CyberChef</h1>
</div>

#### The Cyber Swiss Army Knife

<!-- badges -->
[![build](https://img.shields.io/badge/x)](https://ci.example)

| CI | foo |
| --- | --- |

CyberChef is a simple, intuitive web app for carrying out all manner of &quot;cyber&quot; operations within a web browser.
"#;
    let got = first_paragraph(t).expect("prose");
    assert!(got.contains("simple, intuitive web app"), "{got}");
    assert!(got.contains("\"cyber\""), "{got}");
    assert!(!got.contains("]("), "{got}");
    assert!(!got.contains("| CI"), "{got}");
    assert!(!got.contains("img.shields"), "{got}");
}

fn write_git_origin(dir: &Path, url: &str) {
    fs::create_dir_all(dir.join(".git")).unwrap();
    fs::write(
        dir.join(".git").join("config"),
        format!("[remote \"origin\"]\n\turl = {url}\n"),
    )
    .unwrap();
}

#[test]
fn nested_godot_probe_and_missing_engine() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-godot-{nanos}"));
    let repo = home.join("Projects").join("Deck-of-doom");
    fs::create_dir_all(repo.join("game")).unwrap();
    write_git_origin(&repo, "https://github.com/acme/Deck-of-doom.git");
    fs::write(
        repo.join("README.md"),
        "# Deck of Doom\n\nA Godot 4 game. Open `game/project.godot`.\n",
    )
    .unwrap();
    fs::write(
        repo.join("game").join("project.godot"),
        "config_version=5\n[application]\nconfig/name=\"Deck of Doom\"\n",
    )
    .unwrap();
    fs::write(repo.join("game").join("icon.svg"), b"<svg></svg>").unwrap();
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::empty()),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("Deck-of-doom"))
        .expect("indexed");
    assert!(tool.launch_command.is_empty(), "got {}", tool.launch_command);
    assert_eq!(tool.intent, RunIntent::GuiGame);
    assert!(
        tool.caveat.as_deref().unwrap_or("").contains("install Godot"),
        "{:?}",
        tool.caveat
    );
    assert!(
        tool.citations.iter().any(|c| c
            .path
            .as_deref()
            .unwrap_or("")
            .contains("project.godot")
            || c.note.to_ascii_lowercase().contains("godot")),
        "{:?}",
        tool.citations
    );
    assert!(tool.tags.iter().any(|t| t == "godot"));
    assert_eq!(tool.runtime, Runtime::Godot);
    assert!(
        tool.icon_path
            .as_deref()
            .is_some_and(|p| p.ends_with("icon.svg")),
        "{:?}",
        tool.icon_path
    );
    let desc = tool.description.as_deref().unwrap_or("");
    assert!(desc.contains("Godot 4"), "{desc}");
    assert_eq!(tool.plan_status, "missing-runtime");
    assert_eq!(tool.role, "game");
    assert!(tool.host_needs.iter().any(|n| n.name == "Godot" && !n.found));
    let with_engine = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::with_godot("godot")),
        ..ScanOptions::default()
    });
    let run = with_engine
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("Deck-of-doom"))
        .expect("indexed");
    assert_eq!(run.launch_command, "godot --path game");
    assert_eq!(run.plan_status, "ready");
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn root_godot_project() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-godot-root-{nanos}"));
    let repo = home.join("Projects").join("arena");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/arena.git");
    fs::write(repo.join("project.godot"), "config_version=5\n").unwrap();
    fs::write(repo.join("README.md"), "# Arena\n\nA game.\n").unwrap();
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::with_godot("godot4")),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("arena"))
        .expect("indexed");
    assert_eq!(tool.launch_command, "godot4 --path .");
    assert_eq!(tool.intent, RunIntent::GuiGame);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn web_app_scripts_dev_scan() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-web-{nanos}"));
    let repo = home.join("Projects").join("site");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/site.git");
    fs::write(
        repo.join("package.json"),
        r#"{"name":"site","scripts":{"dev":"vite"},"repository":"https://github.com/acme/site"}"#,
    )
    .unwrap();
    let mut host = HostProfile::empty();
    host.npm = true;
    host.node = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("site"))
        .expect("indexed");
    assert_eq!(tool.launch_command, "npm run dev");
    assert_eq!(tool.intent, RunIntent::DevServer);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn python_pyproject_scripts_scan() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-py-{nanos}"));
    let repo = home.join("Projects").join("chop");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/chop.git");
    fs::write(
        repo.join("pyproject.toml"),
        "[project]\nname = \"chop\"\n[project.scripts]\nchop = \"chop.cli:main\"\n",
    )
    .unwrap();
    let mut host = HostProfile::empty();
    host.uv = true;
    host.python3 = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("chop"))
        .expect("indexed");
    assert_eq!(tool.launch_command, "uv run chop");
    assert_eq!(tool.intent, RunIntent::Cli);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn docs_only_repo_scan() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-docs-{nanos}"));
    let repo = home.join("Projects").join("guide");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/guide.git");
    fs::write(repo.join("README.md"), "# Guide\n\nHow to cook pasta.\n").unwrap();
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::empty()),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("guide"))
        .expect("indexed");
    assert!(tool.launch_command.is_empty());
    assert_eq!(tool.intent, RunIntent::DocsOnly);
    assert_eq!(tool.caveat.as_deref(), Some("Docs-only repository"));
    assert!(tool.tags.iter().any(|t| t == "docs-only"));
    assert_eq!(tool.description.as_deref(), Some("How to cook pasta."));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn cargo_workspace_no_default_run_scan() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-ws-{nanos}"));
    let repo = home.join("Projects").join("workspace");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/workspace.git");
    fs::write(
        repo.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/foo\"]\n",
    )
    .unwrap();
    fs::write(repo.join("README.md"), "# WS\n\nA rust workspace.\n").unwrap();
    let mut host = HostProfile::empty();
    host.cargo = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("workspace"))
        .expect("indexed");
    assert!(tool.launch_command.is_empty(), "{}", tool.launch_command);
    assert_eq!(tool.intent, RunIntent::Inspect);
    assert!(
        tool.caveat.as_deref().unwrap_or("").contains("default-run"),
        "{:?}",
        tool.caveat
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn iconless_repo_has_no_remote_url_guess() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-nologo-{nanos}"));
    let repo = home.join("Projects").join("nologo");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/acme/nologo.git");
    fs::write(repo.join("README.md"), "# NoLogo\n\nPlain text only.\n").unwrap();
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::empty()),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("nologo"))
        .expect("indexed");
    assert!(tool.icon_path.is_none());
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn sanitize_never_emits_empty_link_leftovers() {
    assert!(sanitize_prose("[] (").is_none());
    assert!(sanitize_prose("[] (https://example.com)").is_none());
    assert!(sanitize_prose("[![build](https://img.shields.io/badge/x)](https://ci)").is_none());
    let got = sanitize_prose(
        "<h1>CyberChef</h1>\n\n[![build](https://img.shields.io/badge/x)](https://ci)\n\nCyberChef is a simple, intuitive web app for carrying out all manner of &quot;cyber&quot; operations.\n",
    )
    .expect("prose");
    assert!(got.contains("simple, intuitive web app"), "{got}");
    assert!(!got.contains("[]"), "{got}");
    assert!(!got.contains("]("), "{got}");
    assert!(!got.contains("shields"), "{got}");
}

#[test]
fn cyberchef_html_readme_uses_manifest_description() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-chef-{nanos}"));
    let repo = home.join("Projects").join("CyberChef");
    fs::create_dir_all(&repo).unwrap();
    write_git_origin(&repo, "https://github.com/gchq/CyberChef.git");
    fs::write(
        repo.join("README.md"),
        "<img src=\"images/cyberchef-128x128.png\">\n<div align=\"center\">\n<h1>CyberChef</h1>\n</div>\n\n[![build](https://img.shields.io/badge/x)](https://ci.example)\n\n| CI | foo |\n| --- | --- |\n\n[] (https://empty.example)\n",
    )
    .unwrap();
    fs::write(
        repo.join("package.json"),
        r#"{"name":"cyberchef","description":"The Cyber Swiss Army Knife - a web app for encryption, encoding, compression and data analysis.","scripts":{"start":"http-server"}}"#,
    )
    .unwrap();
    let mut host = HostProfile::empty();
    host.npm = true;
    host.node = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    let tool = tools
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("CyberChef"))
        .expect("indexed");
    let desc = tool.description.as_deref().unwrap_or("");
    assert!(desc.contains("Cyber Swiss Army Knife"), "{desc}");
    assert!(!desc.contains("[]"), "{desc}");
    assert!(!desc.contains("]("), "{desc}");
    assert!(!desc.contains("<"), "{desc}");
    let _ = fs::remove_dir_all(&home);
}

fn write_go_cli(home: &Path, name: &str) {
    let repo = home.join("Projects").join(name);
    fs::create_dir_all(repo.join("cmd").join(name)).unwrap();
    write_git_origin(&repo, &format!("https://github.com/acme/{name}.git"));
    fs::write(
        repo.join("go.mod"),
        format!("module github.com/acme/{name}\n\ngo 1.21\n"),
    )
    .unwrap();
    fs::write(
        repo.join("cmd").join(name).join("main.go"),
        "package main\nfunc main() {}\n",
    )
    .unwrap();
    fs::write(
        repo.join("README.md"),
        format!("<h1>{name}</h1>\n\n[![build](https://img.shields.io/badge/x)](https://ci)\n\n[] (https://x)\n"),
    )
    .unwrap();
}

#[test]
fn go_cli_ffuf_nuclei_subfinder() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-gocli-{nanos}"));
    for name in ["ffuf", "nuclei", "subfinder"] {
        write_go_cli(&home, name);
    }
    let mut host = HostProfile::empty();
    host.go = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    for name in ["ffuf", "nuclei", "subfinder"] {
        let tool = tools
            .iter()
            .find(|t| t.github_repo.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("missing {name} in {tools:?}"));
        assert_eq!(tool.launch_command, format!("go run ./cmd/{name}"));
        assert_eq!(tool.intent, RunIntent::Cli);
        assert_eq!(tool.runtime, Runtime::Go);
        assert_eq!(tool.role, "cli");
        assert_eq!(tool.plan_status, "ready");
        let desc = tool.description.as_deref().unwrap_or("");
        assert!(!desc.is_empty(), "{name} blank desc");
        assert!(!desc.contains("[]"), "{name} {desc}");
        assert!(desc.to_ascii_lowercase().contains("go"), "{name} {desc}");
        let entry = format!("cmd/{name}/main.go");
        assert_eq!(tool.entry_path.as_deref(), Some(entry.as_str()));
    }
    let missing = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(HostProfile::empty()),
        ..ScanOptions::default()
    });
    let nuclei = missing
        .iter()
        .find(|t| t.github_repo.as_deref() == Some("nuclei"))
        .expect("nuclei");
    assert!(nuclei.launch_command.is_empty());
    assert_eq!(nuclei.plan_status, "missing-runtime");
    assert!(nuclei.caveat.as_deref().unwrap_or("").contains("install Go"));
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn npm_missing_node_modules_momentum_portfolio() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-webmiss-{nanos}"));
    for name in ["Momentum", "Portfolio"] {
        let repo = home.join("Projects").join(name);
        fs::create_dir_all(&repo).unwrap();
        write_git_origin(&repo, &format!("https://github.com/acme/{name}.git"));
        fs::write(
            repo.join("package.json"),
            r#"{"name":"app","scripts":{"dev":"vite"},"devDependencies":{"vite":"5.0.0"}}"#,
        )
        .unwrap();
        fs::write(repo.join("README.md"), format!("# {name}\n\n[] (https://x)\n")).unwrap();
    }
    let mut host = HostProfile::empty();
    host.npm = true;
    host.node = true;
    let tools = scan(&ScanOptions {
        roots: vec![home.join("Projects")],
        host: Some(host),
        ..ScanOptions::default()
    });
    for name in ["Momentum", "Portfolio"] {
        let tool = tools
            .iter()
            .find(|t| t.github_repo.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(tool.launch_command, "npm run dev");
        assert_eq!(tool.intent, RunIntent::DevServer);
        assert_eq!(tool.plan_status, "missing-runtime");
        assert_eq!(tool.caveat.as_deref(), Some("Run npm install first"));
        let desc = tool.description.as_deref().unwrap_or("");
        assert!(!desc.is_empty(), "{name} blank");
        assert!(!desc.contains("[]"), "{name} {desc}");
        assert!(desc.to_ascii_lowercase().contains("web") || desc.contains("Vite"), "{name} {desc}");
        assert_eq!(tool.role, "web");
        assert_eq!(tool.framework.as_deref(), Some("Vite"));
    }
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn home_root_uses_shallow_depth_and_prunes_cargo() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-home-budget-{nanos}"));
    fs::create_dir_all(home.join("near").join(".git")).unwrap();
    fs::write(
        home.join("near").join(".git").join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/near.git\n",
    )
    .unwrap();
    fs::create_dir_all(home.join("mid").join("deep").join(".git")).unwrap();
    fs::write(
        home.join("mid")
            .join("deep")
            .join(".git")
            .join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/deep.git\n",
    )
    .unwrap();
    fs::create_dir_all(home.join(".cargo").join("registry")).unwrap();
    fs::write(home.join(".cargo").join("registry").join("x"), b"x").unwrap();
    let progress = Arc::new(Mutex::new(ScanProgress::default()));
    let tools = scan(&ScanOptions {
        roots: vec![home.clone()],
        home: Some(home.clone()),
        max_home_depth: 1,
        progress: Some(progress.clone()),
        ..ScanOptions::default()
    });
    assert!(
        tools.iter().any(|t| t.github_repo.as_deref() == Some("near")),
        "shallow home repo, got {tools:?}"
    );
    assert!(
        tools
            .iter()
            .all(|t| t.github_repo.as_deref() != Some("deep")),
        "home depth cap must skip nested clones"
    );
    assert!(tools.iter().all(|t| !t.path.contains(".cargo")));
    let p = progress.lock().unwrap();
    assert!(p.dirs_visited > 0);
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn scan_honors_cancel_flag() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let home = std::env::temp_dir().join(format!("gitdock-cancel-{nanos}"));
    fs::create_dir_all(home.join("Projects").join("hello").join(".git")).unwrap();
    fs::write(
        home.join("Projects")
            .join("hello")
            .join(".git")
            .join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/hello.git\n",
    )
    .unwrap();
    let cancel = Arc::new(AtomicBool::new(true));
    let tools = scan(&ScanOptions {
        roots: vec![home.clone()],
        cancel: Some(cancel),
        ..ScanOptions::default()
    });
    assert!(tools.is_empty());
    let _ = fs::remove_dir_all(&home);
}
