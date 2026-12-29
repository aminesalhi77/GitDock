# Testing

## Automated (library + CLI)

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Covered automatically:

- GitHub URL parsing (https, ssh, git@, git+ssh, git+https) and manifest `repository` fields
- `.git/config` origin extraction
- Runtime detection (Cargo.toml → Rust, Python shebang)
- Duplicate clone grouping by `github_owner/github_repo`
- Exclude paths (`node_modules`, `.git/objects`, Trash, `Library/Caches`, `AppData/Local/Temp`)
- Hidden-dir skip except `~/.local/bin`
- Confidence tiers on a fake home tree (repo, AppImage, script, `.desktop`, unknown Downloads binary)
- `.desktop` Exec quoting, `%` escaping, Freedesktop validation, `Path=` working dir
- macOS `Info.plist` / `open -a` launcher script
- Windows PowerShell `.lnk` command and `.bat` fallback
- Untrusted launch refused without `--confirm`; empty launch command does not exec
- Index upsert preserves favorites; forget suppresses rescan

## Tauri desktop

On a machine with WebKitGTK (Linux), WebView2 (Windows), or WKWebView (macOS) and crates.io:

```sh
rm -f .cargo/config.toml   # CI only: use crates.io for the Tauri graph
npm install
npm run tauri build -- --bundles deb,rpm,pacman,appimage   # Linux
```

Tag pushes run `.github/workflows/release.yml` on `ubuntu-latest`, `macos-latest`, and `windows-latest`.

## Manual smoke checklist

- [ ] `npm run tauri dev` opens a native window (not a browser tab)
- [ ] First scan finishes without hanging on a realistic home directory
- [ ] `~/.local/bin` tools appear; `~/.cache` does not
- [ ] Detected tools appear as icon cards with name and kind
- [ ] Search (`/` then type) filters the grid
- [ ] Click opens the detail panel; double-click / Launch starts the tool
- [ ] CLI tool opens in a terminal emulator (`wt` on Windows, Terminal.app on macOS)
- [ ] GUI tool starts without a terminal
- [ ] AppImage starts, or a FUSE error is shown if FUSE is missing (Linux)
- [ ] Untrusted first launch shows the exact command and requires confirmation
- [ ] Create desktop icon writes a valid `.desktop` / `.app` / `.lnk` and launches
- [ ] Favorite, Forget, Open folder, Open README, Open GitHub from the context menu
- [ ] Light / dark theme toggle persists across restart (config + localStorage); first run follows OS `prefers-color-scheme`
- [ ] First open shows cached tools or starts a scan — not a blank “Ready” grid
- [ ] Rescan updates the grid and status chip
- [ ] Empty All lists scanned folders plus Configure roots / Rescan
- [ ] Empty states for Favorites / Untrusted are readable, not blank
- [ ] IPC or scan errors appear in the banner, not only the console
- [ ] Runtime pills and `N clones` badges show on cards that share a GitHub repo
- [ ] Untrusted confirmation modal shows the exact command; confirming persists trust
- [ ] Open folder / README / GitHub / editor from the context menu
- [ ] Toggle trust and Forget from the context menu
- [ ] `Ctrl+K` / `Cmd+K` palette: type, ArrowUp/Down, Enter launches, Esc closes
- [ ] `/` focuses search; Esc clears selection and closes modals
- [ ] Grid / compact list toggle survives reload (`localStorage`)
- [ ] Check updates marks git repos for Needs Update without running a full scan
- [ ] Working directory in the detail panel is saved and used on launch
- [ ] Light and dark themes cover palette, toasts, context menu, empty state, and detail
- [ ] Toast appears for scan complete, favorites, and desktop icon
- [ ] Add/remove custom tags in the detail panel; click a tag to filter
- [ ] Export catalog JSON and import it without replacing an existing local path
- [ ] Prune missing tools removes gone paths only
- [ ] GitHub metadata stays off during scan; Refresh metadata fills stars/release when enabled
