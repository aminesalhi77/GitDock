# Decisions

## UI framework: Tauri v2 (Phase 10)

GitDock is a Tauri v2 desktop app (`src-tauri/`, frontend in `src/`). Core logic stays in `crates/gitdock-core` and is exposed as `#[tauri::command]` handlers. The previous localhost HTTP UI is kept only as an optional CLI (`gitdock serve`, default bind `127.0.0.1:4781`).

Tauri was chosen over egui because the existing icon-grid CSS already met the visual bar, and Tauri v2 is the requested cross-platform shell (Windows / macOS / Linux). `src-tauri` is **not** a member of the library workspace so `cargo test` at the repo root does not compile WebKit. Cargo fetches from **crates.io** (no `replace-with = "vendored-sources"`). `vendor/` remains only as an optional airgapped snapshot of serde.

Linux linking needs WebKitGTK 4.1. See `BUILD_LOCALLY.md`. This sandbox cannot `apt-get` or reach crates.io, so `npx tauri build` is not run here; GitHub Actions and the developer machine are the intended compile hosts.

Linux ships the `pacman` bundle only. `deb`, `rpm`, and `appimage` are deliberately not built.

## Crate budget and vendoring

crates.io is blocked in the implementation sandbox. The library workspace vendors `serde` / `serde_json` only. Everything else in `gitdock-core` uses `std`. The Tauri crate (`tauri` 2) is a dependency of `src-tauri` alone.

| Concern | Decision |
| --- | --- |
| Directory walking | Hand-written walk; hidden dirs skipped except explicit roots such as `~/.local/bin`; also skip `Library/Caches` and `AppData/Local/Temp` |
| Git config | Small INI parser in `git.rs` |
| Index | SQLite (`rusqlite` bundled) under `GITDOCK_DATA_DIR` / Tauri `app_data_dir()`, with JSON import of legacy `index.json` |
| Desktop pin | Linux `.desktop`; macOS `.app` bundle; Windows `.lnk` via PowerShell COM (`.bat` fallback) |
| GitHub metadata | Opt-in `curl` to `api.github.com` only |

## Scan policy extras

Hidden directories under `$HOME` are skipped so `.cache`, `.npm`, `.rustup` do not hang the scan, **except** allowed hidden roots (`~/.local/bin`, `~/.local/share/applications`). Walking a gated hidden folder (`.local`, `AppData`, `Library`) only follows the allowed child, so `.local/share` is not fully traversed. `.git` is never walked; `.git/config` is read as a single file. Directories named `vendor`, plus media folders (`Pictures`, `Videos`, `Music`, `Movies`, `Steam`, `snap`), are skipped. Dedicated project roots (`Projects`, `src`, `Documents/GitHub`, `Downloads`, `Developer`, `%LOCALAPPDATA%\Programs`, …) are scanned before `$HOME`. From `$HOME` itself, GitDock also enters folders with a project signal (`.git`, `Cargo.toml`, `package.json`, `go.mod`, `pyproject.toml`, `.github`, README) and first-level folders whose immediate child has that signal, so `~/GitDock` and `~/acme/cli` are found. Media, Steam, snap, `Library`, and `AppData` stay skipped.

## Launch / AppImage

AppImages (Linux) get `chmod +x` then a direct spawn. Missing FUSE is reported. macOS GUI `.app` uses `open -a`. Windows CLI uses `wt` / `powershell` / `cmd`.

## Theme and first scan (Phase 12)

`AppConfig.theme` defaults to `system` (follows `prefers-color-scheme` until the user toggles). An explicit light/dark choice is stored in `config.json` and `localStorage` (`gitdock.theme`). Dark tokens use warm charcoal (`#14110e`), not `#000000`. Burnt-orange is reserved for primary actions (Rescan / Launch / Save).

Tauri `run()` and `gitdock serve` call `AppState::start_scan()` after load. `begin_scan` marks status `scanning` on the caller thread so the UI never observes a stale idle while the worker starts. A cached `index.json` is shown immediately; a first-open empty grid still lists scan roots and offers Configure roots / Rescan. IPC and scan failures surface in the UI banner.

## Provenance, runtime, duplicates (Phase 13)

GitHub owner/repo comes from `remote.origin.url` (HTTPS and SSH) and from GitHub URLs in README and manifests. Runtime is inferred read-only from sibling manifests and shebangs (`rust`, `python`, `node`, `go`, `shell`, `appimage`, `desktop-entry`, `binary`). Tools that share the same `owner/repo` get `clone_count` for the UI badge. Scanning still never executes candidates.

## Launch overrides (Phase 14)

`working_dir` and `env_vars` live on the tool record and in index overrides. An empty launch command opens README or the folder — never a blind exec. Untrusted first launch stays behind the in-app modal. Linux `.desktop` writes `Path=` when a working dir is set; macOS wrapper scripts `cd`; Windows shortcuts set `WorkingDirectory`.

## Power-user UX (Phase 15)

Command palette is frontend-only over `list_tools`. Check updates is opt-in and runs `git fetch --dry-run` only; the scanner stays offline.

## Visual language (Phase 16)

Light `#F5F4F0` / dark `#14110e`, 1px borders, Lucide-style inline SVG, orange only on primary actions. Toasts are non-blocking.

## License (Phase 17)

Dual-licensed MIT OR Apache-2.0.

## Discover and downloads (Phase 19)

Discover is an opt-in GitHub search UI. The scanner stays offline. Network happens only after the user opens Discover and searches, or clicks Install. There is still no pull, push, Issues, Actions, or PR UI — GitDock is not a GitHub dashboard.

Release-asset scoring remains in core (Linux AppImage/tar.gz, macOS dmg, Windows msi/exe) for checksummed archives. Names are sanitized (no `..` / separators). Archives are listed first and rejected on zip-slip. SHA-256 is checked when a checksum asset is present. Failures delete the partial file. Binaries are never executed on download. **Install in the UI is `git clone` (Phase 24),** not a GitHub release-asset file.

GitHub HTTP uses `curl` to `api.github.com` (plus GitHub release CDNs for assets). An optional token lives in `config.json` only and is never written to the git repo or logs. Search/release JSON is cached in memory for three minutes. Rate-limit responses surface in the Discover banner.

## Color accents (Phase 19)

`AppConfig.accent` is one of `terracotta` (default), `ocean`, `forest`, `amber`, `violet`, `slate`, plus `system` (theme tokens, terracotta fallback). The UI sets `data-accent` and CSS variables `--accent`, `--accent-hover`, `--accent-soft`, `--accent-text` so primary buttons stay contrast-safe on light `#F5F4F0` and dark `#14110e`. The choice is stored in `config.json` and `localStorage` (`gitdock.accent`). `prefers-reduced-motion` disables animation. Tauri CSP stays least-privilege (`object-src 'none'`, `base-uri 'self'`, `form-action 'none'`); the webview never connects to GitHub.

## Hardening (Phase 20)

Archive extract lists members first and rejects zip-slip, absolute paths, drive prefixes, and symlink/hardlink entries. After extract, leftover symlinks are deleted and Unix execute bits are cleared until the user trusts/launches the tool. `.part` files are removed on cancel or error. When a release checksum asset exists, SHA-256 is verified; a mismatch deletes the file, and a listed-but-unreadable checksum is a visible warning (download stays untrusted).

`AppConfig::export_public()` is the backup/catalog JSON: it never includes `github_token`. Debug formatting redacts the token. `gitdock serve` binds loopback only (`127.0.0.1` / `[::1]`) and does not send `Access-Control-Allow-Origin: *`. HTTP request bodies are capped at 256 KiB.

Clone badges count only high-confidence git origins that share owner/repo. README/manifest GitHub URLs must match the directory name (or be the sole URL); noisy multi-repo READMEs are ignored so forks, mirrors, and vendored mentions do not look like extra clones.

Desktop package version is `0.3.0` in `package.json` and `src-tauri/tauri.conf.json`. Every manifest (`package.json`, `tauri.conf.json`, Cargo workspace and app crates) and the UI version string read `0.3.0`.

## GitHub-only launcher and repo icons (Phase 21)

`AppConfig.github_only` defaults to true and now drives **scan and** the All list. The walker treats `.git` as a beacon: it reads `remote.origin.url` (never `.git/objects`) and stops descending that checkout. Only `github.com` origins are indexed unless **Also index git with no GitHub remote** is on. AppImages and `.desktop` entries without GitHub metadata are skipped unless **Also index AppImages and desktop entries** is on, or the topbar **Local** control turns `github_only` off (which rescans). Discover `downloaded` records still survive a later scan. Settings is grouped Scan / GitHub / Appearance to match the rest of the GitDock chrome.

Repo icons are resolved in order: `assets/icon.{png,svg}`, `assets/logo.{png,svg}`, `app-icon.png`, `src-tauri/icons/icon.png`, `public/icon.png`, `docs/logo.png`, then root `icon`/`logo` png/svg, then a sibling `.desktop` `Icon=` (relative name or path under that directory; no icon-theme walk). Served only via existing `tool_icon` / `/api/icon` when the file is under the tool tree, png/svg/ico, not under `.git`/`.ssh`/similar, and ≤ 2 MiB. Missing or blocked icons used an accent-soft tile with a monogram (Phase 22); the current fallback is a language glyph, never letters (Phase 25).

## Run plan, nested probe, fallback icons (Phase 22)

Scan stays read-only and offline. After a `.git` beacon, GitDock does a bounded nested probe (depth 3, 200 files, skip `.git` / `node_modules` / `target` / `.godot` / venv / vendor) so nested `project.godot` is found. `HostProfile` is PATH + Flatpak **directory** presence (no spawn). A deterministic `LaunchPlan` stores one argv plus `intent` / `caveat` (`gui-game`, `dev-server`, `cli`, `docs-only`, `inspect`). Missing Godot or a Cargo workspace without `default-run` leaves Launch empty; the UI Inspects (README) instead of a dead-end error. Icons never mount guessed `raw.githubusercontent.com` URLs: local `tool_icon` only after decode; missing icons use a language glyph (Phase 25), not a letter monogram. README prose skips HTML/badges/tables and unwraps `[text](url)`. UI motion is `transform`/`opacity` only, gated by `prefers-reduced-motion`.

## SQLite + React/shadcn (Phase 23)

The deterministic brain is unchanged: nested probe, `HostProfile`, single-argv `LaunchPlan`, Inspect fallback, prose extraction, no LLM/ML, no scan-time exec, no guessed GitHub icon URLs.

Persistence is `gitdock.sqlite` (WAL, `foreign_keys=ON`, versioned `schema_migrations`). Tables: `tools` (full JSON record + query columns), `run_plans`, `citations`, `overrides`, `forgotten`, `scan_history`, `meta`. Writes use a transaction and return `Result` — never swallowed. Tauri commands that hit the DB are `async` and run `spawn_blocking`. `GITDOCK_DATA_DIR` is set from Tauri `app_data_dir()` at setup; CLI still uses XDG/`LOCALAPPDATA`.

The desktop UI is React 18 + Vite + Tailwind + shadcn-style primitives (`src/`, tokens `#F5F4F0` / `#14110e`). Icons stay fallback-first with an off-DOM decode gate. Motion is `transform`/`opacity` with a global `prefers-reduced-motion` kill-switch. IPC command names are unchanged (`src/lib/ipc.ts`). `gitdock serve` still embeds the previous vanilla page from `legacy/` as a no-build HTTP fallback.

## Discover Install is git clone (Phase 24)

Discover **Install** runs the OS `git clone` of `https://github.com/owner/repo.git` into Settings / `~/Downloads` / `$HOME` (`AppConfig.download_dir`). Progress is clone output, not a release-asset byte bar. After a successful clone the checkout is indexed like any other GitHub origin. JSON catalogs are not launchable tools. Fork on a card opens `https://github.com/owner/repo/fork` in the browser — it does not create a fork, PR, or local remote inside GitDock.

## Card face and grid actions (Phase 25)

The 64px card face is **tool logo first, then language glyph**. Glyphs are line marks for rust / python / node / go / godot / shell / appimage / git — never letter logos. The owner avatar is only a tiny chip, never the card face. Home cards show **Start + Fork**; Discover cards show **Clone + Fork** plus language / stars / forks. Clicking the card still slides the detail pane.

## Skins (Phase 26)

`AppConfig.skin` is one of `paper` (default), `forge`, `garden`, `night`. Skins change radius, type, density, and chrome — not only accent hue. The UI sets `data-skin` on `<html>`. The choice is stored in `config.json` and `localStorage` (`gitdock.skin`). Unknown values normalize to `paper`. Night also switches theme to dark. Accent swatches remain under Appearance. GitDock does not ship a mock PRs / Issues / Actions dashboard as a theme.

## Identity

Authors are “GitDock Contributors”.
