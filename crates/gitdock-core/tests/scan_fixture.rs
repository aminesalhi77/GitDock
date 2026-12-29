//! Integration fixture: a temporary home-like tree covering Section 10.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use gitdock_core::scan::{scan, ScanOptions, is_excluded_path};
use gitdock_core::tool::{Runtime, ToolKind, CONFIDENCE_HIGH_APPIMAGE, CONFIDENCE_HIGH_DESKTOP, CONFIDENCE_HIGH_GIT, CONFIDENCE_LOW};

fn write(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

#[cfg(unix)]
fn make_exec(path: &Path, body: &[u8]) {
    use std::os::unix::fs::PermissionsExt;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut f = File::create(path).unwrap();
    f.write_all(body).unwrap();
    drop(f);
    let mut perms = fs::metadata(path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms).unwrap();
}

#[cfg(not(unix))]
fn make_exec(path: &Path, body: &[u8]) {
    write(path, std::str::from_utf8(body).unwrap_or("x"));
}

fn unique_home() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("gitdock-fixture-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn build_tree(home: &Path) {
    // High: fake GitHub repo
    write(
        &home.join("Projects/hello/.git/config"),
        r#"[core]
	repositoryformatversion = 0
[remote "origin"]
	url = https://github.com/acme/hello.git
"#,
    );
    write(
        &home.join("Projects/hello/README.md"),
        "# hello\n\nA demo tool from GitHub.\n",
    );
    write(&home.join("Projects/hello/src/main.rs"), "fn main() {}\n");
    write(
        &home.join("Projects/hello/Cargo.toml"),
        "[package]\nname = \"hello\"\nrepository = \"https://github.com/acme/hello.git\"\n",
    );
    // Duplicate clone of the same GitHub repo under a different path.
    write(
        &home.join("src/hello-clone/.git/config"),
        r#"[core]
	repositoryformatversion = 0
[remote "origin"]
	url = git@github.com:acme/hello.git
"#,
    );
    write(
        &home.join("src/hello-clone/README.md"),
        "# hello clone\n",
    );
    // Must not be traversed
    write(
        &home.join("Projects/hello/node_modules/leftpad/index.js"),
        "module.exports = 1;\n",
    );
    write(
        &home.join("Projects/hello/.git/objects/pack/dummy"),
        "not-a-real-object",
    );

    // High: AppImage stub
    make_exec(home.join("Downloads/CoolTool.AppImage").as_path(), b"stub-appimage");

    // Medium/high: CLI script next to a GitHub README
    write(
        &home.join("bin/mycmd/README.md"),
        "https://github.com/acme/mycmd\n",
    );
    make_exec(
        home.join("bin/mycmd/mycmd").as_path(),
        b"#!/bin/sh\necho hi\n",
    );

    // High: .desktop pointing at an existing binary
    make_exec(home.join("apps/realbin").as_path(), b"#!/bin/sh\necho desktop\n");
    write(
        &home.join("apps/foo.desktop"),
        &format!(
            "[Desktop Entry]\nType=Application\nName=Foo App\nExec={}\nTerminal=true\n",
            home.join("apps/realbin").display()
        ),
    );

    // Low: unrelated executable in Downloads
    make_exec(home.join("Downloads/mystery.bin").as_path(), b"#!/bin/sh\necho mystery\n");
}

#[test]
fn fixture_detects_expected_tiers_and_skips_excludes() {
    let home = unique_home();
    build_tree(&home);

    let opts = ScanOptions {
        roots: vec![
            home.join("Projects"),
            home.join("Downloads"),
            home.join("bin"),
            home.join("apps"),
            home.join("src"),
        ],
        include_unknown_executables: false,
        github_only: false,
        include_local_apps: true,
        ..ScanOptions::default()
    };
    let tools = scan(&opts);

    let hello = tools.iter().find(|t| t.github_repo.as_deref() == Some("hello"));
    assert!(hello.is_some(), "expected GitHub repo, got {tools:?}");
    let hello = hello.unwrap();
    assert_eq!(hello.kind, ToolKind::Repo);
    assert!((hello.confidence_score - CONFIDENCE_HIGH_GIT).abs() < 0.001);
    assert_eq!(hello.github_owner.as_deref(), Some("acme"));
    assert_eq!(hello.runtime, Runtime::Rust);
    assert!(
        hello.clone_count >= 2,
        "duplicate clone of acme/hello should be flagged, clone_count={}",
        hello.clone_count
    );

    let app = tools
        .iter()
        .find(|t| t.kind == ToolKind::Appimage)
        .expect("appimage");
    assert!(app.path.ends_with("CoolTool.AppImage"));
    assert!((app.confidence_score - CONFIDENCE_HIGH_APPIMAGE).abs() < 0.001);

    let desk = tools
        .iter()
        .find(|t| t.kind == ToolKind::DesktopEntry)
        .expect("desktop");
    assert_eq!(desk.name, "Foo App");
    assert!((desk.confidence_score - CONFIDENCE_HIGH_DESKTOP).abs() < 0.001);

    let mycmd = tools.iter().find(|t| t.path.contains("mycmd"));
    assert!(mycmd.is_some(), "expected mycmd tool from shebang+README, got {tools:?}");
    let mycmd = mycmd.unwrap();
    assert!(
        mycmd.kind == ToolKind::Script || mycmd.kind == ToolKind::Repo,
        "mycmd kind {:?}",
        mycmd.kind
    );
    assert!(mycmd.confidence_score >= 0.6);

    assert!(
        tools.iter().all(|t| !t.path.contains("mystery")),
        "unknown Downloads executable must be omitted without opt-in"
    );

    // Exclude checks
    assert!(is_excluded_path(
        &home.join("Projects/hello/node_modules/leftpad/index.js")
    ));
    assert!(is_excluded_path(
        &home.join("Projects/hello/.git/objects/pack/dummy")
    ));
    assert!(tools.iter().all(|t| !t.path.contains("node_modules")));
    assert!(tools.iter().all(|t| !t.path.contains(".git/objects")));

    // Opt-in unknown executables
    let opts2 = ScanOptions {
        include_unknown_executables: true,
        ..opts
    };
    let tools2 = scan(&opts2);
    let mystery = tools2.iter().find(|t| t.path.contains("mystery.bin"));
    assert!(mystery.is_some());
    let mystery = mystery.unwrap();
    assert!((mystery.confidence_score - CONFIDENCE_LOW).abs() < 0.001);
    assert!(!mystery.trusted);

    let _ = fs::remove_dir_all(&home);
}

#[test]
fn scans_dot_local_bin_from_home_root() {
    let home = unique_home();
    write(
        &home.join(".local/bin/README.md"),
        "https://github.com/acme/localbin\n",
    );
    make_exec(
        home.join(".local/bin/localbin").as_path(),
        b"#!/bin/sh\necho local\n",
    );
    write(&home.join(".cache/secret.sh"), "#!/bin/sh\necho no\n");
    make_exec(home.join(".cache/secret.sh").as_path(), b"#!/bin/sh\necho no\n");

    let opts = ScanOptions {
        roots: vec![home.clone()],
        include_unknown_executables: false,
        ..ScanOptions::default()
    };
    let tools = scan(&opts);
    assert!(
        tools.iter().any(|t| t.path.contains(".local/bin") || t.name == "localbin"),
        "expected ~/.local/bin tool, got {tools:?}"
    );
    assert!(
        tools.iter().all(|t| !t.path.contains(".cache")),
        "must not index .cache"
    );
    let _ = fs::remove_dir_all(&home);
}
