#!/usr/bin/env bash
# Usage: build-appimage.sh <binary> <output directory>
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
binary="$(realpath "$1")"
mkdir -p "$2"
out="$(realpath "$2")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
id="io.github.dlogan99.PurchasePriority.SlintTrial"
cp "$here/ppa-slint-trial.desktop" "$work/$id.desktop"
cp "$here/../../packaging/ppa.svg" "$work/$id.svg"

tool="$work/linuxdeploy-x86_64.AppImage"
curl --fail --location --silent --show-error \
  https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage \
  --output "$tool"
echo "c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d  $tool" | sha256sum --check
chmod +x "$tool"

# The font licences must travel with the fonts embedded in the binary.
for licence in "$here"/fonts/*/OFL.txt; do
  install -Dm644 "$licence" "$work/AppDir/usr/share/doc/ppa-slint-trial/$(basename "$(dirname "$licence")")-OFL.txt"
done

export APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64
export LDAI_OUTPUT="$out/PPA-slint-trial-x86_64.AppImage"
# Slint loads the keyboard libraries at run time, so linuxdeploy cannot find them by itself.
"$tool" --appdir "$work/AppDir" --executable "$binary" \
  --library /usr/lib/x86_64-linux-gnu/libxkbcommon.so.0 \
  --library /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 \
  --desktop-file "$work/$id.desktop" --icon-file "$work/$id.svg" --output appimage
chmod +x "$LDAI_OUTPUT"
cp "$here/demo.ppa" "$out/"
(cd "$out" && sha256sum PPA-slint-trial-x86_64.AppImage demo.ppa > SHA256SUMS)
