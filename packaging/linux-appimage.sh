#!/usr/bin/env bash
set -euo pipefail

# Run from the repository root on Ubuntu 22.04 x86_64 after building the desktop binary.
root="$(pwd)"
tools="$root/target/packaging-tools"
appdir="$root/target/Ppa.AppDir"
desktop_assets="$root/target/desktop-integration"
app_id="io.github.dlogan99.PurchasePriority"
binary="$root/target/x86_64-unknown-linux-gnu/release/ppa-desktop"
mkdir -p "$tools" "$root/dist"
mkdir -p "$desktop_assets"
cp packaging/ppa.desktop "$desktop_assets/$app_id.desktop"
cp packaging/ppa.svg "$desktop_assets/$app_id.svg"
test -x "$binary"
rm -rf "$appdir"

curl --fail --location --silent --show-error \
  https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage \
  --output "$tools/linuxdeploy-x86_64.AppImage"
curl --fail --location --silent --show-error \
  https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/7a3fbc31a9e5075073ff8790f26effbac5f84453/linuxdeploy-plugin-gtk.sh \
  --output "$tools/linuxdeploy-plugin-gtk.sh"
(cd "$tools" && sha256sum --check <<'SUMS'
c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d  linuxdeploy-x86_64.AppImage
b0f4cbc684a0103a9651f0955b635eaea0096b3a66c0f5a2c2aa337960375171  linuxdeploy-plugin-gtk.sh
SUMS
)
chmod +x "$tools/linuxdeploy-x86_64.AppImage" "$tools/linuxdeploy-plugin-gtk.sh"
export PATH="$tools:$PATH"
export APPIMAGE_EXTRACT_AND_RUN=1
export DEPLOY_GTK_VERSION=3
export ARCH=x86_64
export LDAI_OUTPUT="$root/dist/PPA-linux-x86_64.AppImage"
"$tools/linuxdeploy-x86_64.AppImage" \
  --appdir "$appdir" --executable "$binary" \
  --desktop-file "$desktop_assets/$app_id.desktop" --icon-file "$desktop_assets/$app_id.svg" \
  --plugin gtk --output appimage
test -s "$LDAI_OUTPUT"
chmod +x "$LDAI_OUTPUT"
(cd "$root/dist" && sha256sum PPA-linux-x86_64.AppImage > SHA256SUMS)
