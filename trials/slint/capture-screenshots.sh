#!/usr/bin/env bash
# Usage: capture-screenshots.sh <binary> <output directory>
# Each capture re-runs this script as: <binary> <output directory> <style> <width> <height> <display>
# Everything is driven by the keyboard, in a namespace without any network.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
binary="$(realpath "$1")"
mkdir -p "$2"
out="$(realpath "$2")"

if (($# == 2)); then
  display=120
  for style in reactor deco; do
    for size in "1600 1000" "1060 540"; do
      # shellcheck disable=SC2086
      echo "$binary" "$out" $style $size $display
      display=$((display + 1))
    done
  done | NO_AT_BRIDGE=1 xargs -n 6 -P 4 timeout -k 5s 90s unshare --user --map-root-user --net bash "$0"
  exit
fi

style=$3 width=$4 height=$5
export DISPLAY=":$6"
tmpdir="$(mktemp -d)"
# An AppImage unpacks itself here, so parallel captures do not share a copy.
export TMPDIR="$tmpdir"
xserver="" app=""
stop() {
  for pid in "$app" "$xserver"; do
    [[ -n "$pid" ]] || continue
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  done
  rm -rf "$tmpdir"
}
trap stop EXIT
die() {
  echo "$style ${width}x$height: $1" >&2
  cat "$tmpdir/log" >&2 || true
  exit 1
}
if (exec 3<>/dev/tcp/1.1.1.1/443) 2>/dev/null; then die "the network is reachable"; fi

[[ ! -e "/tmp/.X$6-lock" ]] || die "display $DISPLAY is already in use"
Xvfb "$DISPLAY" -screen 0 "${width}x${height}x24" -nolisten tcp -noreset >"$tmpdir/log" 2>&1 &
xserver=$!
for _ in {1..100}; do
  xdotool getmouselocation >/dev/null 2>&1 && break
  sleep 0.1
done
xdotool getmouselocation >/dev/null 2>&1 || die "Xvfb not ready"

cp "$here/demo.ppa" "$tmpdir/trial.ppa"
PPA_SLINT_TRACE=1 PPA_DATA_FILE="$tmpdir/trial.ppa" "$binary" --style "$style" >>"$tmpdir/log" 2>&1 &
app=$!
wid=""
for _ in {1..100}; do
  kill -0 "$app" 2>/dev/null || die "application exited early"
  wid=$(xdotool search --onlyvisible --name '^Purchase Priority: Slint trial$' 2>/dev/null | head -n 1) || true
  [[ -n "$wid" ]] && break
  sleep 0.1
done
[[ -n "$wid" ]] || die "no application window appeared"
# There is no window manager, so place, size and focus the window directly.
xdotool windowmove "$wid" 0 0 windowsize "$wid" "$width" "$height"
sleep 1
xdotool windowfocus "$wid" mousemove "$((width - 1))" "$((height - 1))"

keys() { xdotool key --delay 60 "$@"; }
write() { xdotool type --delay 40 "$1"; }
shoot() {
  sleep 1
  kill -0 "$app" 2>/dev/null || die "application exited early"
  import -window root "$out/$style-$1-${width}x$height.png"
}

shoot register
keys ctrl+n
write "Bicycle repair kit"
if [[ "$style" == reactor ]]; then
  keys Tab; write "48.50"
  keys Tab Tab; write "9"
  keys Tab BackSpace; write "3"
  # Alternative, then the transport dial and the hobby dial.
  keys Tab Tab Tab Tab 4 Tab Tab Tab Tab 3 Tab 2
  shoot add
else
  keys Tab; write "48.50"
  keys Tab; write "9"
  keys Tab BackSpace; write "3"
  shoot add
  # Back is disabled on the first page, so the next stops are the link and Next.
  keys Tab Tab Return
  keys Tab Tab 4 Tab 1
  shoot add-necessity
fi
keys Escape
keys F1
shoot about
grep -m 2 '^trace: [rf]' "$tmpdir/log" | sed "s/^/$style ${width}x$height /" || true
