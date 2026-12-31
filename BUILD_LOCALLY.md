# Build GitDock locally

GitDock is a **Tauri v2** desktop app (React + Vite frontend). The library crates (`gitdock-core`, `gitdock`) also build with plain Cargo. `gitdock-core` uses `rusqlite` with the `bundled` feature (needs a C compiler).

Requires:

- Rust stable 1.88+ (`rustup`)
- Node.js 20+ (npm)
- Platform WebView libraries listed below

From the repository root:

```sh
npm install
npm run tauri build
```

Development:

```sh
npm run tauri dev
```

Do **not** set `source.crates-io.replace-with` in `.cargo/config.toml`. Tauri and its crates come from crates.io.

---

## Arch Linux / CachyOS

```sh
sudo pacman -S --needed \
  rustup \
  nodejs npm \
  webkit2gtk-4.1 \
  base-devel \
  curl wget file \
  openssl \
  appmenu-gtk-module \
  libayatana-appindicator \
  librsvg \
  xdotool
rustup default stable
npm install
npm run tauri build
```

CachyOS is Arch-based; the same packages apply. `npm run tauri build` currently bundles **pacman only**. Then:

```sh
cd src-tauri/target/release/bundle/pacman
makepkg -si
```

Or run the binary at `src-tauri/target/release/gitdock-app`.

---

## Ubuntu / Debian

Ubuntu 24.04+ / Debian 13 (WebKitGTK 4.1):

```sh
sudo apt-get update
sudo apt-get install -y \
  build-essential pkg-config curl wget file \
  libssl-dev libgtk-3-dev \
  libwebkit2gtk-4.1-dev libjavascriptcoregtk-4.1-dev libsoup-3.0-dev \
  librsvg2-dev patchelf libayatana-appindicator3-dev libxdo-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
npm install
npm run tauri build
```

Debian 12 / Ubuntu 22.04 ship WebKitGTK 4.0, which Tauri v2 does **not** use. Use 24.04+, Debian 13, or a backported `libwebkit2gtk-4.1-dev`.

---

## Fedora

```sh
sudo dnf group install -y c-development
sudo dnf install -y \
  webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel \
  gcc-c++ gtk3-devel
npm install
npm run tauri build
```

---

## macOS

```sh
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
# Node 20+ from https://nodejs.org or `brew install node`
npm install
npm run tauri build
```

Produces `.app` and `.dmg` under `src-tauri/target/release/bundle/`.

---

## Windows

1. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload.
2. Install [Rust](https://rustup.rs/) (MSVC toolchain) and [Node.js 20+](https://nodejs.org/).
3. WebView2 is included on Windows 11; on Windows 10 install the [Evergreen runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

```bat
npm install
npm run tauri build
```

Produces `.msi` and NSIS `.exe` under `src-tauri/target/release/bundle/`.

---

## Library / CLI only (no WebView)

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
./target/release/gitdock scan
```

Optional localhost UI (not the desktop app):

```sh
./target/release/gitdock serve --bind 127.0.0.1:4781
```

---

## Building and publishing releases

The [desktop workflow](.github/workflows/release.yml) builds x64 and ARM64 packages for Linux, macOS and Windows. Linux and macOS use native runners. Windows uses the x64 runner with Visual Studio's ARM64 cross tools. The Windows ARM64 NSIS installer runs under emulation and installs a native ARM64 app.

To test a build, select **Actions → Desktop builds and releases → Run workflow** and choose a branch. Download the six artifacts from the run summary. Manual runs and pull requests that change packaging files only build and upload artifacts.

To publish a release from a reviewed commit on `main`:

1. Keep the app version in `src-tauri/tauri.conf.json`, the Cargo manifests and `package.json` in sync. Commit the updated lockfiles, including `src-tauri/Cargo.lock`. CI uses `npm ci` and Cargo's `--locked` flag.
2. Tag that commit with `v` followed by the exact app version. For version `0.3.0`, run `git tag v0.3.0` and `git push origin v0.3.0` in the repository that should host the release.
3. Check the run summary. After all six targets succeed, the publish job checks the ten files, generates `SHA256SUMS.txt` and publishes one GitHub Release. A version containing a hyphen creates a prerelease.

Only the publish job receives `contents: write`. The workflow uses GitHub's built-in token. It needs no personal access token or signing certificates.
