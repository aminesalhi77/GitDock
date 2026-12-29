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

CachyOS is Arch-based; the same packages apply. Installers land under `src-tauri/target/release/bundle/` (`deb` is not produced on Arch — use `pacman` / AppImage, or install the binary from `src-tauri/target/release/gitdock-app`).

To build only Linux bundles:

```sh
npx tauri build --bundles pacman,appimage,deb,rpm
```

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

## CI

Push a `v*` tag to run `.github/workflows/release.yml` on `ubuntu-latest`, `macos-latest`, and `windows-latest`.
