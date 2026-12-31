#!/usr/bin/env bash
# Run from the repository root after tauri build --target <triple>.
set -euo pipefail

target=${1:?expected a Rust target triple}
version=$(node -p "require('./src-tauri/tauri.conf.json').version")
bundle="src-tauri/target/$target/release/bundle"
case "${target%%-*}" in
  x86_64) arch=x64 ;;
  aarch64) arch=arm64 ;;
  *) echo "Unsupported architecture in $target" >&2; exit 1 ;;
esac

mkdir -p release
case "$target" in
  *-unknown-linux-gnu)
    # Keep the filename and checksum referenced by PKGBUILD intact.
    archive="GitDock_${version}_${target%%-*}.tar.gz"
    tar -czf "release/GitDock-$version-linux-$arch-pacman.tar.gz" \
      -C "$bundle/pacman" PKGBUILD .SRCINFO "$archive"
    ;;
  *-apple-darwin)
    app="$bundle/macos/GitDock.app"
    lipo "$app/Contents/MacOS/gitdock-app" -verify_arch "${arch/x64/x86_64}"
    codesign --verify --deep --strict "$app"
    ditto -c -k --sequesterRsrc --keepParent "$app" "release/GitDock-$version-macos-$arch.app.zip"
    cp "$bundle"/dmg/*.dmg "release/GitDock-$version-macos-$arch.dmg"
    ;;
  *-pc-windows-msvc)
    cp "$bundle/msi/GitDock_${version}_${arch}_"*.msi "release/GitDock-$version-windows-$arch.msi"
    cp "$bundle/nsis/GitDock_${version}_$arch-setup.exe" "release/GitDock-$version-windows-$arch.exe"
    ;;
  *) echo "Unsupported target $target" >&2; exit 1 ;;
esac
