#!/usr/bin/env bash
# Collect the Linux downloads into dist-release/ after `cargo tauri build`.
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
out=dist-release
mkdir -p "$out"

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
app="$stage/VedoraPro-$version"
mkdir "$app"
cp target/release/vedora-pro "$app/"
cp apps/desktop/src-tauri/icons/128x128@2x.png "$app/vedora-pro.png"
cp LICENSE THIRD-PARTY-LICENSES.md "$app/"
cat > "$app/README.txt" <<TXT
Vedora Pro $version - portable version for Linux

Run ./vedora-pro from this folder. Nothing is installed.
It uses your system's WebKitGTK. If it does not start, install that once:
  Ubuntu / Debian:  sudo apt install libwebkit2gtk-4.1-0
  Fedora:           sudo dnf install webkit2gtk4.1
  Arch:             sudo pacman -S webkit2gtk-4.1
TXT
tar -C "$stage" -cJf "$out/VedoraPro-$version-linux-x64-portable.tar.xz" "VedoraPro-$version"

bundle=target/release/bundle
for f in "$bundle"/deb/*.deb; do cp "$f" "$out/VedoraPro-$version-linux-x64.deb"; done
for f in "$bundle"/rpm/*.rpm; do cp "$f" "$out/VedoraPro-$version-linux-x64.rpm"; done
for f in "$bundle"/appimage/*.AppImage; do cp "$f" "$out/VedoraPro-$version-linux-x64.AppImage"; done
ls -l "$out"
