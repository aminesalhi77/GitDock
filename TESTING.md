# Testing

## Automated

```sh
cargo test
cargo clippy -- -D warnings
```

Covered automatically:

- GitHub URL parsing (https, ssh, git@)
- `.git/config` origin extraction
- Exclude paths (`node_modules`, `.git/objects`, Trash)
- Confidence tiers on a fake home tree (repo, AppImage, script, `.desktop`, unknown Downloads binary)
- `.desktop` Exec quoting, `%` escaping, Freedesktop validation
- Untrusted launch refused without `--confirm`
- Index upsert preserves favorites; forget suppresses rescan

## Manual smoke checklist

- [ ] `cargo build --release` and `./target/release/gitdock` opens the UI
- [ ] First scan finishes without hanging on a realistic home directory
- [ ] Detected tools appear as icon cards with name and kind
- [ ] Search (`/` then type) filters the grid
- [ ] Click opens the detail panel; double-click / Launch starts the tool
- [ ] CLI tool opens in a terminal emulator
- [ ] GUI tool starts without a terminal
- [ ] AppImage starts, or a FUSE error is shown if FUSE is missing
- [ ] Untrusted first launch shows the exact command and requires confirmation
- [ ] Create desktop icon writes `~/.local/share/applications/gitdock-*.desktop` and the file launches from the menu
- [ ] Favorite, Forget, Open folder, Open README, Open GitHub from the context menu
- [ ] Light / dark theme toggle
- [ ] Rescan updates the grid and status chip
- [ ] Empty states for All / Favorites / Untrusted are readable, not blank
