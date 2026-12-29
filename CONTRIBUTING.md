# Contributing

## Library / CLI

Install a current stable Rust toolchain (1.88 or newer). The library workspace vendors crates under `vendor/` and builds offline:

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

If `cargo` is not on `PATH`, `source scripts/env.sh`.

## Desktop (Tauri v2)

```sh
npm install
npm run tauri dev
```

Linux also needs `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, and `librsvg2-dev`. GitHub Actions installs these on `ubuntu-latest`. Do not add `src-tauri` to the root Cargo workspace; that would force crates.io during `cargo test`.

## Layout

- `crates/gitdock-core` — scan, index, launch, pin, platform modules
- `crates/gitdock` — optional CLI (`scan`, `serve`, …)
- `src/` — HTML/CSS/JS icon grid (Tauri frontend; also used by `gitdock serve`)
- `src-tauri/` — Tauri v2 shell and `#[tauri::command]` bindings
- `vendor/` — crates.io replacements for the library workspace only

## Rules

- Do not execute candidate binaries during scans.
- Do not send local paths or file contents to the network.
- Do not add telemetry.
- Record framework or crate-budget changes in `DECISIONS.md`.
- Keep the visual language: warm neutrals, 8px spacing, 12px radius, no emoji as primary iconography.
