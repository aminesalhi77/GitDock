# Contributing

## Setup

Install a current stable Rust toolchain (1.88 or newer). This repository vendors crates under `vendor/` and builds offline:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
```

If `cargo` is not on `PATH`, `source scripts/env.sh`.

## Layout

- `crates/gitdock-core` — scan, index, launch, desktop entries
- `crates/gitdock` — CLI and the local HTTP UI
- `crates/gitdock/ui` — HTML/CSS/JS for the icon grid
- `vendor/` — crates.io replacements; do not fetch new crates without vendoring them and documenting the reason in `DECISIONS.md`

## Rules

- Do not execute candidate binaries during scans.
- Do not send local paths or file contents to the network.
- Do not add telemetry.
- Record framework or crate-budget changes in `DECISIONS.md`.
- Keep the visual language in Section 7 of the product spec: warm neutrals, 8px spacing, 12px radius, no emoji as primary iconography.

## Tests

Add unit tests next to the code they cover. The home-like integration fixture lives in `crates/gitdock-core/tests/scan_fixture.rs`. Manual checks are listed in `TESTING.md`.
