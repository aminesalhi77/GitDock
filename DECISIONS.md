# Decisions

## UI framework: embedded HTTP UI (not Tauri, not egui)

Tauri v2 cannot be built here: webkit2gtk/GTK development headers are absent and the system package network is blocked. egui/eframe would meet the single-binary goal but pulls a 100+ crate windowing/GPU tree (winit, glutin/wgpu, arboard, …) that cannot be fetched from crates.io.

GitDock is therefore a single Rust binary that serves a first-party HTML/CSS/JS icon-grid UI over `std::net::TcpListener` and opens it with `xdg-open`. The visual bar in Section 7 is implemented in CSS (warm-neutral palette, 8px spacing, 12px radius, Lucide-style inline SVG, 150ms ease-out). Runtime has no Node dependency. Do not switch frameworks without a new entry in this file.

## Crate budget and vendoring

crates.io, index.crates.io, and static.crates.io are blocked in this environment (TLS reset). rustup’s dist host is also blocked. The compiler/std/clippy/rustfmt were obtained from the npm registry packages `@rustbin/rustc-1.88.0-x86_64-unknown-linux-gnu`, `@rustbin/cargo-1.88.0-x86_64-unknown-linux-gnu`, `@rustbin/rust-std-1.88.0-x86_64-unknown-linux-gnu`, `@rustbin/clippy-1.88.0-x86_64-unknown-linux-gnu`, and `@rustbin/rustfmt-1.88.0-x86_64-unknown-linux-gnu`.

Cargo is configured for a directory source under `vendor/` (cloned from GitHub). Only `serde` and `serde_json` (plus their compile-time closure) are external crates. Everything else uses `std`:

| Concern | Decision |
| --- | --- |
| Directory walking | Hand-written walk with mandatory excludes, 50 MiB read cap, symlink depth ≤ 1, hidden-dir skip, 8-level / 100k-entry caps |
| Git config | Small INI parser in `git.rs` (no gix-config / git2) |
| SQLite index | JSON document store at `$XDG_DATA_HOME/gitdock/index.json` with upsert-by-id, prune-missing, and user overrides. rusqlite is not vendored because it needs `cc` + the sqlite amalgamation and crates.io |
| Errors | Local `Error` type (no thiserror/anyhow) |
| Time | Civil date from Unix seconds (no chrono) |
| Paths | `$HOME` / XDG env vars (no dirs crate) |
| notify | `watch` cargo feature enables mtime polling with debounce; Access-only reads that do not change mtime are ignored |
| GitHub metadata | Opt-in; uses the `curl` binary against `api.github.com` only (owner/repo in the URL). Never sends local paths or file contents. No reqwest/TLS crate |
| Desktop entries | Hand-written Freedesktop files |

## Scan policy extras

Hidden directories under `$HOME` are skipped so `.cache`, `.npm`, `.rustup`, and similar trees do not hang the scan. Explicit extra roots still include `$HOME/.local/bin` and `$XDG_DATA_HOME/applications`. `.git` is never walked; `.git/config` is read as a single file. Directories named `vendor` are skipped so Cargo vendor trees (and this repo’s `vendor/`) are not indexed as tools.

## Launch / AppImage

AppImages get `chmod +x` then a direct spawn. If the process exits immediately and stderr mentions FUSE, the error tells the user to install fuse3 rather than failing silently.

## Identity

Authors are “GitDock Contributors”. No Arena AI attribution anywhere.
