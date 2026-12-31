<p align="center">
  <img src="media/gitdock-logo.png" width="88" alt="GitDock mark">
</p>

<h1 align="center">GitDock</h1>

<p align="center">
  <strong>Your local GitHub tools, docked and launchable.</strong><br>
  Scan the machine · clone from Discover · start, pin, or inspect — never a blind exec.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.3.0-c45c26?style=flat-square" alt="0.2.0">
  <img src="https://img.shields.io/badge/linux-pacman-2f6f4e?style=flat-square" alt="Linux">
  <img src="https://img.shields.io/badge/macOS-app%20%7C%20dmg-4a5560?style=flat-square" alt="macOS">
  <img src="https://img.shields.io/badge/windows-msi%20%7C%20nsis-1f6f8b?style=flat-square" alt="Windows">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-575148?style=flat-square" alt="License">
</p>

<p align="center">
  <img src="media/hero.jpg" width="720" alt="GitDock — warm desk, terracotta glow, sliding dock of local GitHub tools">
</p>

<p align="center">
  <img src="media/slide.gif" width="440" alt="Detail pane slides in over 480ms">
  &nbsp;
  <img src="media/theme.gif" width="440" alt="Light and dark themes">
</p>

<p align="center">
  <img src="media/discover.gif" width="720" alt="Discover search and git clone progress">
</p>

---

## What it is

GitDock is a **Tauri v2** desktop app. It walks your project folders (read-only), finds tools that came from GitHub, and puts them in a searchable icon grid. Click a card and the **grid slides left** — Start, Fork, View, README, Install, Return live in the side pane. Discover searches public GitHub and **Install runs `git clone`** into Downloads (or home, or the folder in Settings).

The scanner **never executes** candidates, never calls an LLM, and never guesses `raw.githubusercontent.com` icon URLs.

| Layer | Path |
| --- | --- |
| Scan, launch, clone, SQLite index | `crates/gitdock-core` |
| Desktop shell (IPC) | `src-tauri/` |
| UI (React + Vite + Tailwind) | `src/` |
| Optional localhost fallback | `gitdock serve` (`legacy/`) |

---

## Install

Need **Rust 1.88+**, **Node 20+**, **git** (for Discover clone), and the WebView stack for your OS. Full notes: [BUILD_LOCALLY.md](BUILD_LOCALLY.md).

### Linux — Ubuntu 24.04+ / Debian 13

```sh
sudo apt-get update
sudo apt-get install -y \
  build-essential pkg-config curl wget file git \
  libssl-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev \
  librsvg2-dev patchelf libayatana-appindicator3-dev libxdo-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri build
```

The Linux build produces the **pacman** bundle only (`src-tauri/target/release/bundle/pacman/`). `.deb`, `.rpm`, and AppImage are not built. Debian 12 / Ubuntu 22.04 ship WebKitGTK **4.0** — Tauri v2 needs **4.1**.

Run the binary directly:

```sh
./src-tauri/target/release/gitdock-app
```

### Linux — Fedora

```sh
sudo dnf group install -y c-development
sudo dnf install -y \
  git webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel \
  gcc-c++ gtk3-devel
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri build
```

### Linux — Arch / CachyOS

```sh
sudo pacman -S --needed \
  rustup nodejs npm git \
  webkit2gtk-4.1 base-devel curl wget file openssl \
  appmenu-gtk-module libayatana-appindicator librsvg xdotool
rustup default stable

git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri build
```

CachyOS / Arch: `npm run tauri build` makes a **pacman** package only.

```sh
cd src-tauri/target/release/bundle/pacman
makepkg -si
```

### macOS

```sh
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
# Node 20+: https://nodejs.org  or  brew install node git

git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri build
open src-tauri/target/release/bundle/dmg
```

Produces `.app` and `.dmg` (macOS 10.15+).

### Windows

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) — **Desktop development with C++**
2. [Rust](https://rustup.rs/) (MSVC) and [Node.js 20+](https://nodejs.org/)
3. [Git for Windows](https://git-scm.com/download/win)
4. WebView2 is on Windows 11; Windows 10 needs the [Evergreen runtime](https://developer.microsoft.com/microsoft-edge/webview2/)

```bat
git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri build
```

Produces `.msi` and NSIS `.exe` under `src-tauri/target/release/bundle/`.

### Prebuilt binaries

Choose **x64** for Intel or AMD, or **arm64** for Apple silicon and other 64-bit ARM devices. Download the matching file from [GitHub Releases](https://github.com/aminesalhi77/GitDock/releases).

| Platform | Package for each architecture |
| --- | --- |
| Arch Linux / CachyOS | Extract `-pacman.tar.gz`, then run `makepkg -si` in the directory containing `PKGBUILD`. Keep the inner archive alongside it. |
| macOS | Open the `.dmg` or extract the `.app.zip`. |
| Windows | Run either the `.msi` or the NSIS `.exe` installer. |

Each release includes `SHA256SUMS.txt`. The macOS app uses an ad hoc signature and has no Apple notarization. Windows installers are unsigned. Your OS may show a warning.

See [Building and publishing releases](BUILD_LOCALLY.md#building-and-publishing-releases) for manual builds and tag requirements.

### Development

```sh
git clone https://github.com/aminesalhi77/GitDock.git
cd GitDock
npm install
npm run tauri dev
```

The UI talks to Rust through **Tauri IPC**, not HTTP.

---

## First five minutes

1. Launch GitDock. It scans (read-only) and fills the grid.
2. **/** focuses search. **Ctrl+K** / **Cmd+K** is the command palette. **Enter** starts the selected tool.
3. Click a card — the grid **slides left** (~480ms). **Start** runs it. **README** is its own button (Start never opens the README).
4. **Discover** → type a repo → Search → **Install** runs:

   ```sh
   git clone https://github.com/owner/repo.git
   ```

   Destination: Settings clone folder, else **Downloads**, else **$HOME** (`folder/repo`). Cancel stops git. Nothing is launched until you press Start.
5. Untrusted tools show the exact command before the first run.

<p align="center">
  <img src="media/grid-light.jpg" width="430" alt="Light grid">
  &nbsp;
  <img src="media/grid-dark.jpg" width="430" alt="Dark grid">
</p>

<p align="center">
  <img src="media/discover.jpg" width="430" alt="Discover">
  &nbsp;
  <img src="media/detail.jpg" width="430" alt="Detail pane">
</p>

---

## What it detects

Scan never runs binaries, scripts, or README install commands. It reads metadata (50 MiB cap), names, modes, and a few text files.

**High confidence**

- Directory whose `.git/config` `remote.origin.url` is `github.com/owner/repo`
- GitHub release extraction (README GitHub URL + executable / AppImage)
- `*.AppImage`, `.desktop` with a real `Exec=`, macOS `.app`

**Medium confidence**

- GitHub URL in `README.md`, `package.json`, `Cargo.toml`, `pyproject.toml`, or `go.mod`
- Makefile / manifest plus a binary in `target/release`, `dist`, or `bin`
- Shebang script in a GitHub checkout

**Low confidence**

- Bare executable in Downloads with no GitHub trail — **Untrusted**, hidden unless *Include unknown executables* is on

Skipped: `.git/**` objects (config is read), `node_modules`, `target`, `.venv`, `__pycache__`, caches, Trash, Pictures/Videos/Music, Steam, snap. Hidden dirs except roots like `~/.local/bin`. Symlinks: one hop.

---

## Motion

| Beat | Timing |
| --- | --- |
| Detail pane width + slide | 480ms `cubic-bezier(0.22, 1, 0.36, 1)` |
| Card rise / stagger | 420ms, 28ms per card |
| Toasts | 320ms in, 280ms out |
| Discover search | spinner + skeleton cards |
| Clone progress | git `%` / object counts |
| `prefers-reduced-motion` | animations off |

Light `#F5F4F0` · dark `#14110e` · accents terracotta, ocean, forest, amber, violet, slate.

---

## Launch

- GUI binaries and `.desktop` run directly.
- CLI opens `$TERMINAL`, then Linux `x-terminal-emulator` / `gnome-terminal` / `konsole` / `alacritty` / `kitty` / `xterm`; macOS Terminal.app; Windows `wt` / PowerShell / `cmd`.
- AppImages: `chmod +x` then spawn; missing FUSE is explained.
- No runnable command → **inspect message** (missing Go/Node/Godot, docs-only). Not README.
- JSON, catalogs, checksums, archives are **not** spawned.
- macOS `.app` → `open -a`.

---

## Pin

| OS | Where |
| --- | --- |
| Linux | `~/.local/share/applications/gitdock-<slug>.desktop` (Desktop copy if that folder exists) |
| macOS | `~/Applications/GitDock-<slug>.app` |
| Windows | Start Menu `.lnk` (`WScript.Shell`, batch fallback) |

---

## Safety

- Scan is read-only. No `npm install`, `cargo build`, `pip install`, or README recipes.
- GitHub API is off until you search in Discover or opt in to metadata. Only `https://api.github.com/…`. Local paths are never uploaded.
- Discover **Install** is `git clone` of `github.com/owner/repo` only — not an arbitrary URL.
- Optional token in Settings is stored locally, never logged.
- `gitdock serve` binds loopback only (`127.0.0.1` / `[::1]`).
- Check updates is optional `git fetch --dry-run`.
- No telemetry.
- Untrusted first launch: in-app confirm with the exact command.

---

## Keyboard

| Key | Action |
| --- | --- |
| `/` | Search |
| `Ctrl+K` / `Cmd+K` | Command palette |
| `Enter` | Start selected |
| `Esc` | Close pane / palette |
| Double-click card | Start |

---

## CLI (optional)

Library workspace builds offline from `vendor/` (serde). Desktop Tauri crates come from crates.io.

```sh
source scripts/env.sh   # if cargo is in ~/.cargo/bin
cargo build --release
cargo test
cargo clippy -- -D warnings
./target/release/gitdock scan
./target/release/gitdock list
./target/release/gitdock launch <id> [--confirm]
./target/release/gitdock pin <id>
./target/release/gitdock serve --bind 127.0.0.1:4781
```

`serve` is a localhost HTTP copy of the UI, **not** the desktop app.

---

## Repo map

```
crates/gitdock-core   scan, HostProfile, LaunchPlan, clone, SQLite
crates/gitdock        CLI + optional serve
src-tauri             Tauri v2
src                   React UI
legacy                HTTP fallback assets
scripts/env.sh        cargo on PATH
BUILD_LOCALLY.md      OS WebView packages
TESTING.md            how we test
```

---

## License

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE](LICENSE).

<p align="center">
  <img src="media/gitdock-logo.png" width="40" alt="">
  <br>
  <sub>GitDock 0.3.0 · local GitHub tools, docked.</sub>
</p>
