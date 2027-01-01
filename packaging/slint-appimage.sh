#!/usr/bin/env bash
# Usage: slint-appimage.sh <binary> <output directory>
# Run on Ubuntu 22.04 x86_64, so that the AppImage also works on older systems.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
binary="$(realpath "$1")"
mkdir -p "$2"
out="$(realpath "$2")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
id="io.github.dlogan99.PurchasePriority.Preview"
appdir="$work/AppDir"
libraries="/usr/lib/x86_64-linux-gnu"
cp "$root/packaging/ppa-preview.desktop" "$work/$id.desktop"
cp "$root/packaging/ppa.svg" "$work/$id.svg"

download() { curl --fail --location --silent --show-error "$1" --output "$work/$2"; }
download https://github.com/linuxdeploy/linuxdeploy/releases/download/1-alpha-20251107-1/linuxdeploy-x86_64.AppImage linuxdeploy
download https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 runtime
(cd "$work" && sha256sum --check <<'SUMS'
c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d  linuxdeploy
2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  runtime
SUMS
)
chmod +x "$work/linuxdeploy"

# The font licences must travel with the fonts embedded in the binary.
for licence in "$root"/desktop/fonts/*/OFL.txt; do
  install -Dm644 "$licence" "$appdir/usr/share/doc/ppa-slint/$(basename "$(dirname "$licence")")-OFL.txt"
done

export APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64
"$work/linuxdeploy" --appdir "$appdir" --executable "$binary" \
  --desktop-file "$work/$id.desktop" --icon-file "$work/$id.svg"

# Slint loads the keyboard libraries at run time. The system's own copies match its keyboard data,
# so these are kept out of the search path. The app uses them only if the system has none.
for library in libxkbcommon.so.0 libxkbcommon-x11.so.0 libxcb-xkb.so.1; do
  install -Dm644 "$libraries/$library" "$appdir/usr/lib/keyboard/$library"
done
for package in libxkbcommon0 libxkbcommon-x11-0 libxcb-xkb1; do
  install -Dm644 "/usr/share/doc/$package/copyright" "$appdir/usr/share/doc/$package/copyright"
done

# Run only the packing plugin: linuxdeploy itself would copy libxkbcommon into the search path again.
(cd "$work" && ./linuxdeploy --appimage-extract >/dev/null)
export LDAI_RUNTIME_FILE="$work/runtime"
export LDAI_OUTPUT="$out/PPA-slint-preview-x86_64.AppImage"
"$work/squashfs-root/usr/bin/linuxdeploy-plugin-appimage" --appdir "$appdir"
chmod +x "$LDAI_OUTPUT"
(cd "$out" && sha256sum PPA-slint-preview-x86_64.AppImage > SHA256SUMS)
