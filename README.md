# GitDock

**Your local GitHub tools, docked and launchable.**

A cross-platform desktop application that scans the home directory, detects tools that came from GitHub, indexes them as launchable entries, shows them in a searchable icon grid (or compact list), and pins them as desktop / Start Menu / Applications entries.

**Architecture:** `crates/gitdock-core` (deterministic scan, HostProfile, LaunchPlan, SQLite index) → Tauri v2 IPC in `src-tauri/` → React + Vite + Tailwind + shadcn/ui in `src/`. Optional `gitdock serve` is a localhost HTTP fallback (`legacy/`), not the desktop app. The scanner never uses an LLM, never executes candidates, and never guesses `raw.githubusercontent.com` icon URLs.

## Desktop app (Tauri v2)

Requires Rust 1.88+, Node 20+, and platform WebView libraries. Full OS-specific commands: **[BUILD_LOCALLY.md](BUILD_LOCALLY.md)**.

**Linux (Ubuntu 24.04+ / Debian 13)**

```sh
sudo apt-get install -y build-essential pkg-config libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf libssl-dev
npm install
npm run tauri build
```

Installers: `.deb`, `.rpm`, `.pkg.tar.zst` (pacman), and AppImage.

**macOS**

```sh
npm install
npm run tauri build
```

Bundles: `.app` and `.dmg`.

**Windows**

```sh
npm install
npm run tauri build
```

Installers: `.msi` and NSIS `.exe`.

Development:

```sh
npm run tauri dev
```

The UI talks to Rust through Tauri IPC (`invoke`), not HTTP.

## What it detects

GitDock never executes candidate files while scanning. It only reads metadata (with a 50 MiB cap) and looks at names, modes, and a few text files.

**High confidence**

- A directory whose `.git/config` `remote.origin.url` points at `github.com/owner/repo`
- A GitHub release extraction: README containing a GitHub URL plus an executable or AppImage
- `*.AppImage` files
- `.desktop` files whose `Exec=` points at a file that exists
- macOS `.app` bundles

**Medium confidence**

- `README.md`, `package.json`, `Cargo.toml`, `pyproject.toml`, or `go.mod` containing a GitHub URL
- A Makefile / manifest plus a binary in `target/release`, `dist`, or `bin`
- A shebang script whose directory also has a GitHub remote or GitHub README

**Low confidence**

- A bare executable in `Downloads` with no manifest and no GitHub reference

Low-confidence items are **Untrusted**. They are hidden unless you enable *Include unknown executables* in Settings, and the first launch shows the exact command and asks for confirmation.

Mandatory excludes include `.git/**` (config is read, objects are not walked), `node_modules`, `target`, `.venv`, `venv`, `__pycache__`, `.cache`, `.local/share/Trash`, `.DS_Store`, `Library/Caches`, and `AppData/Local/Temp`. Hidden directories are skipped **except** explicit roots such as `~/.local/bin`. Symlinks are followed at most one hop.

## Safety

- Scanning is read-only. GitDock never executes candidate binaries, scripts, or README-suggested install commands during a scan.
- GitHub metadata is off by default. When enabled, GitDock requests `https://api.github.com/repos/owner/repo` only. Local paths and file contents are never sent.
- Discover talks to GitHub only after you search or click Download. There is no clone/fork/PR UI. Downloads are never executed automatically and enter the index as untrusted. Checksums are verified when present; archives reject zip-slip and links.
- Optional `gitdock serve` binds loopback only (`127.0.0.1` / `[::1]`).
- “Check updates” is optional and separate from scanning. It runs `git fetch --dry-run` on detected git repos only.
- No telemetry.
- Untrusted tools require an in-app confirmation that shows the exact command. Trust is stored per tool id.
- GitDock never runs `npm install`, `cargo build`, `pip install`, or README-suggested commands.

## Launch behavior

- GUI binaries and `.desktop` entries run directly.
- CLI tools open `$TERMINAL`, then a platform fallback: Linux `x-terminal-emulator` / `gnome-terminal` / `konsole` / `alacritty` / `kitty` / `xterm`; macOS Terminal.app; Windows `wt` / PowerShell / `cmd`.
- AppImages are marked executable and run; a missing FUSE layer is reported clearly.
- A repo with no runnable command Inspects (opens the README or GitHub page) and shows an explicit caveat — missing Godot, docs-only, or a Cargo workspace without `default-run`. README files and random helper `.py` scripts are never treated as Launch.
- macOS `.app` is opened with `open -a`.

## Pin to desktop

- **Linux:** `~/.local/share/applications/gitdock-<slug>.desktop` (copied to `~/Desktop` when that folder exists). Freedesktop `Exec=` quoting and `%` escaping.
- **macOS:** `~/Applications/GitDock-<slug>.app` (optional Desktop copy).
- **Windows:** Start Menu `.lnk` via `WScript.Shell` (batch-file fallback if PowerShell COM is unavailable).

## CLI (optional)

The library workspace builds offline from `vendor/`:

```sh
source scripts/env.sh   # if cargo lives in ~/.cargo/bin
cargo build --release
cargo test
cargo clippy -- -D warnings
./target/release/gitdock scan
./target/release/gitdock serve --bind 127.0.0.1:4781
```

`serve` is a localhost HTTP fallback of the same UI. It is not the desktop app.

```
gitdock scan [--json] [--include-unknown]
gitdock list
gitdock launch <id> [--confirm]
gitdock pin <id>
gitdock serve [--bind 127.0.0.1:4781]
```

## Features

- Provenance from `remote.origin.url` (HTTPS and SSH) and GitHub URLs in README / `package.json` / `Cargo.toml` / `pyproject.toml` / `go.mod`
- Runtime pills (Rust, Python, Node, Go, Shell, AppImage, …) and duplicate-clone badges
- Command palette (`Ctrl+K` / `Cmd+K`), `/` to search, grid or compact list
- Per-tool working directory, Open in editor (`$EDITOR` then `code`), desktop pin with safe quoting
- Light (`#F5F4F0`) and dark (`#14110e`) themes with persisted toggle

## License

MIT OR Apache-2.0. See `LICENSE-MIT` and `LICENSE`.
