# GitDock

**Your local GitHub tools, docked and launchable.**

A Linux desktop application that scans the home directory, detects tools that came from GitHub, indexes them as launchable entries, shows them in a searchable icon grid, and pins them as desktop icons.

## What it detects

GitDock never executes candidate files while scanning. It only reads metadata (with a 50 MiB cap) and looks at names, modes, and a few text files.

**High confidence**

- A directory whose `.git/config` `remote.origin.url` points at `github.com/owner/repo`
- A GitHub release extraction: README containing a GitHub URL plus an executable or AppImage
- `*.AppImage` files
- `.desktop` files whose `Exec=` points at a file that exists

**Medium confidence**

- `README.md`, `package.json`, `Cargo.toml`, `pyproject.toml`, or `go.mod` containing a GitHub URL
- A Makefile / manifest plus a binary in `target/release`, `dist`, or `bin`
- A shebang script whose directory also has a GitHub remote or GitHub README

**Low confidence**

- A bare executable in `Downloads` with no manifest and no GitHub reference

Low-confidence items are **Untrusted**. They are hidden unless you enable *Include unknown executables* in Settings, and the first launch shows the exact command and asks for confirmation.

Mandatory excludes: `.git/**` (config is read, objects are not walked), `node_modules`, `target`, `.venv`, `venv`, `__pycache__`, `.cache`, `.local/share/Trash`, `.DS_Store`. Symlinks are followed at most one hop.

## Safety

- Scanning is read-only.
- GitHub metadata is off by default. When enabled, GitDock requests `https://api.github.com/repos/owner/repo` only. Local paths and file contents are never sent.
- No telemetry.
- GitDock never runs `npm install`, `cargo build`, `pip install`, or README-suggested commands.

## Launch behavior

- GUI binaries and `.desktop` entries run directly.
- CLI tools open `$TERMINAL`, then `x-terminal-emulator`, `gnome-terminal`, `konsole`, `alacritty`, `kitty`, or `xterm`.
- AppImages are marked executable and run; a missing FUSE layer is reported clearly.
- A repo with no binary opens the README or the GitHub page.

## Desktop icons

*Create desktop icon* writes `~/.local/share/applications/gitdock-<slug>.desktop` (and copies it to `~/Desktop` when that directory exists). Entries follow the Freedesktop spec: `Type=Application`, quoted `Exec=` with escaped `%`, `Terminal=` for CLI tools, `Categories=Development;`.

## Build

Rust 1.88+ (edition 2021). Crates are vendored under `vendor/`; the build does not need crates.io.

```sh
source scripts/env.sh   # if cargo lives in ~/.cargo/bin
cargo build --release
cargo test
cargo clippy -- -D warnings
./target/release/gitdock
```

The UI is served at `http://0.0.0.0:4781` by default (`gitdock serve --bind 127.0.0.1:4781` to restrict).

```
gitdock scan [--json] [--include-unknown]
gitdock list
gitdock launch <id> [--confirm]
gitdock pin <id>
```

Optional cargo features: `watch` (debounced mtime rescans), `github-meta` (same opt-in as Settings).

## License

Apache License 2.0. See `LICENSE`.
