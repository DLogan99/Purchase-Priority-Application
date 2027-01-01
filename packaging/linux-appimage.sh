#!/usr/bin/env bash
# Packs target/release/ppa-desktop into dist/PPA-linux-x86_64.AppImage, with its notices beside it.
# Run on Ubuntu 22.04 x86_64, so that the AppImage also works on older systems.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
binary="$root/target/release/ppa-desktop"
out="$root/dist"
mkdir -p "$out"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
id="io.github.dlogan99.PurchasePriority"
appdir="$work/AppDir"
libraries="/usr/lib/x86_64-linux-gnu"
cp "$root/packaging/ppa.desktop" "$work/$id.desktop"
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

# PPA's licence, and the notices of everything built into the binary, travel with it.
# The notices need cargo-about (see the workflow) and fail on a licence not in about.toml.
doc="$appdir/usr/share/doc/ppa-desktop"
install -Dm644 "$root/LICENSE" "$doc/LICENSE"
# cargo-about only warns when a licence text is missing, such as after a checksum in about.toml goes
# stale, so a warning stops the build too.
(cd "$root" && cargo about generate --locked --config about.toml --manifest-path desktop/Cargo.toml \
  --output-file "$out/THIRD-PARTY-NOTICES.html" about.hbs) 2>"$work/about.log" || { cat "$work/about.log" >&2; exit 1; }
cat "$work/about.log" >&2
if grep -q WARN "$work/about.log"; then echo "the licence notices are incomplete" >&2; exit 1; fi
install -Dm644 "$out/THIRD-PARTY-NOTICES.html" "$doc/THIRD-PARTY-NOTICES.html"
for licence in "$root"/desktop/fonts/*/OFL.txt; do
  install -Dm644 "$licence" "$doc/$(basename "$(dirname "$licence")")-OFL.txt"
done

export APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64
"$work/linuxdeploy" --appdir "$appdir" --executable "$binary" \
  --desktop-file "$work/$id.desktop" --icon-file "$work/$id.svg"

# Every library that linuxdeploy bundled keeps its Debian copyright file.
for library in "$appdir"/usr/lib/*.so*; do
  [ -f "$library" ] || continue
  name="$(basename "$library")"
  owner="$(dpkg -S "*/$name" | head -n 1)" || { echo "no package owns $name" >&2; exit 1; }
  package="${owner%%:*}"
  install -Dm644 "/usr/share/doc/$package/copyright" "$appdir/usr/share/doc/$package/copyright"
done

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
export LDAI_OUTPUT="$out/PPA-linux-x86_64.AppImage"
"$work/squashfs-root/usr/bin/linuxdeploy-plugin-appimage" --appdir "$appdir"
chmod +x "$LDAI_OUTPUT"
(cd "$out" && sha256sum PPA-linux-x86_64.AppImage > SHA256SUMS)
