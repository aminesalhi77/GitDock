mod server;

use std::env;
use std::process::ExitCode;

use gitdock_core::config::AppConfig;
use gitdock_core::desktop::create_desktop_icon;
use gitdock_core::index::ToolIndex;
use gitdock_core::launch::launch;
use gitdock_core::scan::{scan, ScanOptions};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }
    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "serve" | "gui" => match cmd_serve(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("gitdock: {e}");
                ExitCode::FAILURE
            }
        },
        "scan" => cmd_scan(&args[1..]),
        "list" => cmd_list(),
        "launch" => cmd_launch(&args[1..]),
        "pin" => cmd_pin(&args[1..]),
        "forget" => cmd_forget(&args[1..]),
        other => {
            eprintln!("unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "\
GitDock — Your local GitHub tools, docked and launchable.

The desktop UI is the Tauri app (`npm run tauri dev` / the packaged installer).
This binary is the CLI. `serve` is an optional localhost HTTP fallback.

Usage:
  gitdock serve [--bind ADDR] [--watch]
  gitdock scan [--json] [--include-unknown]
  gitdock list
  gitdock launch <id> [--confirm]
  gitdock pin <id>
  gitdock forget <id>

Default serve bind: 127.0.0.1:4781
"
    );
}

fn cmd_serve(args: &[String]) -> Result<(), String> {
    let mut cfg = AppConfig::load().unwrap_or_default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--bind" => {
                i += 1;
                cfg.bind = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| "--bind requires ADDR".to_string())?;
                if !gitdock_core::config::is_loopback_bind(&cfg.bind) {
                    return Err(
                        "serve only binds loopback (127.0.0.1 or [::1])".into(),
                    );
                }
            }
            "--watch" => cfg.watch = true,
            "--include-unknown" => cfg.include_unknown_executables = true,
            flag => return Err(format!("unknown flag {flag}")),
        }
        i += 1;
    }
    server::run(cfg).map_err(|e| e.to_string())
}

fn cmd_scan(args: &[String]) -> ExitCode {
    let json = args.iter().any(|a| a == "--json");
    let include = args.iter().any(|a| a == "--include-unknown");
    let cfg = AppConfig::load().unwrap_or_default();
    let opts = ScanOptions {
        roots: cfg.scan_roots_or_default(),
        include_unknown_executables: include || cfg.include_unknown_executables,
        ..ScanOptions::default()
    };
    let tools = scan(&opts);
    let mut idx = ToolIndex::load().unwrap_or_default();
    idx.upsert_scanned(tools.clone());
    idx.prune_missing();
    if let Err(e) = idx.save() {
        eprintln!("gitdock: failed to save index: {e}");
        return ExitCode::FAILURE;
    }
    if json {
        match serde_json::to_string_pretty(&tools) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        println!("indexed {} tools", tools.len());
        for t in &tools {
            println!(
                "  [{kind}] {name}  {conf:.2}  {path}",
                kind = t.kind,
                name = t.name,
                conf = t.confidence_score,
                path = t.path
            );
        }
    }
    ExitCode::SUCCESS
}

fn cmd_list() -> ExitCode {
    match ToolIndex::load() {
        Ok(idx) => {
            for t in &idx.tools {
                let star = if t.favorite { "*" } else { " " };
                println!("{star} {}  {}  {}", t.id, t.name, t.path);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_launch(args: &[String]) -> ExitCode {
    let confirm = args.iter().any(|a| a == "--confirm");
    let id = args.iter().find(|a| !a.starts_with('-'));
    let Some(id) = id else {
        eprintln!("usage: gitdock launch <id> [--confirm]");
        return ExitCode::FAILURE;
    };
    let idx = match ToolIndex::load() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(tool) = idx.get(id) else {
        eprintln!("unknown tool id {id}");
        return ExitCode::FAILURE;
    };
    match launch(tool, confirm) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pin(args: &[String]) -> ExitCode {
    let Some(id) = args.first() else {
        eprintln!("usage: gitdock pin <id>");
        return ExitCode::FAILURE;
    };
    let idx = match ToolIndex::load() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(tool) = idx.get(id) else {
        eprintln!("unknown tool id {id}");
        return ExitCode::FAILURE;
    };
    match create_desktop_icon(tool, true) {
        Ok(p) => {
            println!("wrote {}", p.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_forget(args: &[String]) -> ExitCode {
    let Some(id) = args.first() else {
        eprintln!("usage: gitdock forget <id>");
        return ExitCode::FAILURE;
    };
    let mut idx = match ToolIndex::load() {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if idx.forget(id) {
        if let Err(e) = idx.save() {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    } else {
        eprintln!("unknown tool id {id}");
        ExitCode::FAILURE
    }
}
