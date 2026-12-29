# Decisions

## UI framework: Tauri v2 (Phase 10)

GitDock is a Tauri v2 desktop app (`src-tauri/`, frontend in `src/`). Core logic stays in `crates/gitdock-core` and is exposed as `#[tauri::command]` handlers. The previous localhost HTTP UI is kept only as an optional CLI (`gitdock serve`, default bind `127.0.0.1:4781`).

Tauri was chosen over egui because the existing icon-grid CSS already met the visual bar, and Tauri v2 is the requested cross-platform shell (Windows / macOS / Linux). `src-tauri` is **not** a member of the library workspace so `cargo test` at the repo root does not compile WebKit. Cargo fetches from **crates.io** (no `replace-with = "vendored-sources"`). `vendor/` remains only as an optional airgapped snapshot of serde.

Linux linking needs WebKitGTK 4.1. See `BUILD_LOCALLY.md`. This sandbox cannot `apt-get` or reach crates.io, so `npx tauri build` is not run here; GitHub Actions and the developer machine are the intended compile hosts.

Pacman is a first-class `tauri-cli` 2.13 bundle target (`deb`, `rpm`, `pacman`, `appimage` on Linux).

## Crate budget and vendoring

crates.io is blocked in the implementation sandbox. The library workspace vendors `serde` / `serde_json` only. Everything else in `gitdock-core` uses `std`. The Tauri crate (`tauri` 2) is a dependency of `src-tauri` alone.

| Concern | Decision |
| --- | --- |
| Directory walking | Hand-written walk; hidden dirs skipped except explicit roots such as `~/.local/bin`; also skip `Library/Caches` and `AppData/Local/Temp` |
| Git config | Small INI parser in `git.rs` |
| Index | JSON document store (not rusqlite) |
| Desktop pin | Linux `.desktop`; macOS `.app` bundle; Windows `.lnk` via PowerShell COM (`.bat` fallback) |
| GitHub metadata | Opt-in `curl` to `api.github.com` only |

## Scan policy extras

Hidden directories under `$HOME` are skipped so `.cache`, `.npm`, `.rustup` do not hang the scan, **except** allowed hidden roots (`~/.local/bin`, `~/.local/share/applications`). `.git` is never walked; `.git/config` is read as a single file. Directories named `vendor` are skipped.

## Launch / AppImage

AppImages (Linux) get `chmod +x` then a direct spawn. Missing FUSE is reported. macOS GUI `.app` uses `open -a`. Windows CLI uses `wt` / `powershell` / `cmd`.

## Theme and first scan (Phase 12)

`AppConfig.theme` defaults to `system` (follows `prefers-color-scheme` until the user toggles). An explicit light/dark choice is stored in `config.json` and `localStorage` (`gitdock.theme`). Dark tokens use warm charcoal (`#14110e`), not `#000000`. Burnt-orange is reserved for primary actions (Rescan / Launch / Save).

Tauri `run()` and `gitdock serve` call `AppState::start_scan()` after load. `begin_scan` marks status `scanning` on the caller thread so the UI never observes a stale idle while the worker starts. A cached `index.json` is shown immediately; a first-open empty grid still lists scan roots and offers Configure roots / Rescan. IPC and scan failures surface in the UI banner.

## Identity

Authors are “GitDock Contributors”. No Arena AI attribution anywhere.
