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
- Accent names persist in `AppConfig` JSON (`terracotta` default; unknown → terracotta)
- Skin names persist in `AppConfig` JSON (`paper` default; `forge` / `garden` / `night`; unknown → paper)
- Downloaded tools tagged `downloaded` survive a later scan if the file still exists
- Loopback-only bind helper rejects `0.0.0.0`
- Clone count ignores medium-confidence README mentions
- Preferred GitHub provenance matches the directory name when READMEs list several URLs
- HTTP/Tauri/JS command names and `/api/*` routes stay in lockstep; no permissive CORS header
- `github_only` defaults true; filter keeps GitHub-origin and Discover downloads, hides bare local bins
- Repo icon candidates prefer `assets/icon.png` over `assets/logo.png` / `docs/logo.png`; empty tree has no icon
- Icon allow-list rejects `.ssh` paths and `..` components
- `.desktop` `Icon=mark` resolves to a sibling `mark.png`; `Icon=../.ssh/id.png` is ignored
- Home scan skips `Pictures` and finds a clone under `Documents/GitHub`; `.local/share` is not fully walked when only `.local/bin` is allowed
- GitHub-only scan indexes a `github.com` `.git` origin, skips GitLab origins and bare AppImages; extras flags bring those back
- Home scan indexes `~/GitDock` from a Cargo.toml GitHub URL and `~/acme/cli` via a nested `.git` origin, without walking `Pictures`
- Desktop UI is version 0.3.0 (React + Vite + Tailwind + shadcn/ui): cards use a tool logo, then a language glyph (never letter logos, never a GitHub profile photo as the 64px face, never guessed `raw.githubusercontent.com` URLs); click slides the grid left for the detail pane (no X); Home cards show Start + Fork; Launch refuses README/random `.py`; empty Launch Inspects with a caveat; Discover Search queries GitHub and shows language + stars + forks; Install on a hit runs `git clone` into Downloads (or home, or Settings) and does not auto-launch
- Index persists to `gitdock.sqlite` (WAL, versioned migrations) under the app data dir; tools, run plans, citations, trust/favorites, and scan history round-trip; legacy `index.json` is imported once
- Nested `game/project.godot` is indexed as `gui-game`; missing Godot binary leaves Launch empty with “install Godot”; root `project.godot` launches `godot --path .` when the engine is on PATH
- Cargo workspace without `default-run` Inspects; `package.json` `scripts.dev` is a `dev-server`; `pyproject.toml` `[project.scripts]` uses `uv run`; docs-only repos keep a `docs-only` badge
- CyberChef-like HTML READMEs extract one prose sentence (no `[]()` crumbs); icon-less repos have no `icon_path`

## Tauri desktop

On a machine with WebKitGTK (Linux), WebView2 (Windows), or WKWebView (macOS) and crates.io:

```sh
npm ci
npm run tauri -- build --bundles pacman -- --locked   # Linux
```

Use a [manual workflow run](BUILD_LOCALLY.md#building-and-publishing-releases) to test packaging without publishing. Check that the six artifacts contain both architectures for each platform and that the publish job is skipped.

## Manual smoke checklist

- [ ] `npm run tauri dev` opens a native window (not a browser tab)
- [ ] First scan finishes without hanging on a realistic home directory
- [ ] `~/.local/bin` tools appear; `~/.cache` does not
- [ ] Detected tools appear as cards: tool logo first, language glyph if no logo — never letter marks; owner photo only as a tiny chip
- [ ] Search (`/` then type) filters the grid
- [ ] Click opens the detail panel; Home cards show Start + Fork; double-click / Start launches when a plan exists
- [ ] CLI tool opens in a terminal emulator (`wt` on Windows, Terminal.app on macOS)
- [ ] GUI tool starts without a terminal
- [ ] Untrusted first launch shows the exact command and requires confirmation
- [ ] Create desktop icon writes a valid `.desktop` / `.app` / `.lnk` and launches
- [ ] Favorite, Forget, Open folder, Open README, Open GitHub from the context menu
- [ ] Light / dark theme toggle persists across restart (config + localStorage); first run follows OS `prefers-color-scheme`
- [ ] Appearance skins Paper / Forge / Garden / Night persist; they change radius, type, and density, not only accent hue; Night switches to dark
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
- [ ] Discover is in the sidebar; opening it does not call GitHub until Search
- [ ] Search lists name, owner, description, language, stars, forks
- [ ] Discover cards show Clone + Fork; Fork opens github.com/owner/repo/fork in the browser (no in-app PR UI)
- [ ] Install / Clone runs `git clone https://github.com/owner/repo.git` into Downloads (or home, or the folder in Settings) and never auto-launches
- [ ] After clone, the checkout is indexed like any other GitHub origin
- [ ] JSON catalogs are not installed as launchable tools
- [ ] Rate-limit copy appears in the Discover banner; retry works after cancel
- [ ] Accent swatches (terracotta / ocean / forest / amber / violet / slate / system) persist across restart
- [ ] Primary buttons stay readable in light and dark for every accent
- [ ] Optional GitHub token field is a password input and is not printed in toasts
- [ ] `prefers-reduced-motion` stops the status-dot pulse
- [ ] Cancelled clones leave no staging folder and no partial folder in the download folder
- [ ] `gitdock serve --bind 0.0.0.0:4781` is refused; `127.0.0.1:4781` works
- [ ] Two clones of the same origin show `N clones`; a README that only mentions the repo does not
- [ ] For each of x64 and ARM64, test the pacman archive with `makepkg -si`, open the macOS app from both the ZIP and DMG, and install the Windows MSI and NSIS packages separately
- [ ] After a version tag is pushed, download all ten packages and `SHA256SUMS.txt` into one directory and run `sha256sum -c SHA256SUMS.txt` on Linux
- [ ] Startup intro plays about 9 s on every launch, then the mark lands on the sidebar icon (same pixels)
- [ ] Settings > Appearance > "Skip startup animation" stops the intro on the next launch; unchecking brings it back
- [ ] "Preview intro" plays the intro once even when skip is checked
- [ ] Intro sound plays with the picture: swoosh at start, footsteps, crane hum, splash-like bubbles, the landing knock, and a rising bell chime as the mark lands
- [ ] Sound is silent when the intro is skipped or reduced motion is on
- [ ] If the webview blocks audio until a click, the first click or key press starts the sound from that point, in sync with the picture
- [ ] Discover search: the window keeps repainting while GitHub is slow, the spinner shows a "Still waiting" note after 8 s, and a stalled request fails within about 30 s
- [ ] Discover install: `git clone --depth 1` finishes for a large repo, and a stalled clone fails with "clone stalled" after 2 minutes instead of hanging
- [ ] All view is GitHub-only by default; Local / Settings “Show non-GitHub local tools” reveals the rest without a new IPC command
- [ ] Repo with `assets/icon.png` shows that image after a short shimmer; repo with no icon shows a language glyph (never letters) and never a broken `[?]` image
- [ ] Icon endpoint refuses paths outside the tool tree and secret dotdirs
- [ ] Nested Godot (`game/project.godot`) Launch is Inspect + “install Godot” unless `godot`/`godot4` is on PATH
- [ ] Docs-only GitHub clones stay in All with a docs-only badge; Launch opens the README
- [ ] `prefers-reduced-motion` stops card/detail/toast motion as well as the status-dot pulse
