#!/usr/bin/env bash
# Usage: capture-ui-screenshots.sh
# Each capture re-runs this script as: <name> <style> <scheme> <width> <height> <display>
set -euo pipefail

binary="target/x86_64-unknown-linux-gnu/release/ppa-desktop"
out="dist/ui-review"

capture() {
  local name=$1 style=$2 scheme=$3 width=$4 height=$5
  local data="$tmpdir/$name.ppa" image="$out/$name.png"
  xserver="" app="" wid=""
  export DISPLAY=":$6"

  stop() {
    for pid in "$app" "$xserver"; do
      [[ -n "$pid" ]] || continue
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
    done
  }
  trap stop EXIT
  die() {
    echo "$name: $1" >&2
    cat "$tmpdir/$name.log" >&2 || true
    exit 1
  }

  cat > "$data" <<STATE
PPA	8
weights	50	30	20
budget	25000
as_of	2026-12-31
revision	0
follow_today	false
appearance	${style}	${scheme}
purchase	1	Transit%20Pass	5,0,0,0,0,0	0,0,0,0,0,0	0	true	2026-12-20	14	1	8500	-	-	-	-	-	-	-
purchase	2	Desk%20Lamp	0,0,0,0,0,0	0,4,0,0,0,0	0	true	2026-12-25	30	0	6400	-	-	-	-	-	-	-
purchase	3	Notebook	0,0,0,0,0,0	4,0,0,0,0,0	0	true	2026-12-26	5	0	1200	-	-	-	-	-	-	-
STATE

  # The lock file check stops us from borrowing someone else's display.
  [[ ! -e "/tmp/.X$6-lock" ]] || die "display $DISPLAY is already in use"
  # -noreset: otherwise the server resets when the readiness probe, its only
  # client, disconnects, and the application can connect mid-reset.
  Xvfb "$DISPLAY" -screen 0 "${width}x${height}x24" -nolisten tcp -noreset >"$tmpdir/$name.log" 2>&1 &
  xserver=$!
  local ready=""
  for _ in {1..100}; do
    if xdotool getmouselocation >/dev/null 2>&1; then
      ready=1
      break
    fi
    sleep 0.1
  done
  kill -0 "$xserver" 2>/dev/null || die "Xvfb exited"
  [[ -n "$ready" ]] || die "Xvfb not ready"

  PPA_DATA_FILE="$data" "$binary" >>"$tmpdir/$name.log" 2>&1 &
  app=$!
  for _ in {1..100}; do
    kill -0 "$app" 2>/dev/null || die "application exited early"
    wid=$(xdotool search --onlyvisible --name '^Purchase Priority Register$' 2>/dev/null | head -n 1) || true
    [[ -n "$wid" ]] && break
    sleep 0.1
  done
  [[ -n "$wid" ]] || die "no application window appeared"

  # There is no window manager, so place and size the window directly.
  xdotool windowmove "$wid" 0 0 windowsize "$wid" "$width" "$height"
  sleep 1
  kill -0 "$app" 2>/dev/null || die "application exited early"
  local geometry expected="0 0 $width $height"
  geometry=$(xdotool getwindowgeometry --shell "$wid" |
    awk -F= '{v[$1]=$2} END {print v["X"], v["Y"], v["WIDTH"], v["HEIGHT"]}')
  [[ "$geometry" == "$expected" ]] || die "window geometry is '$geometry', expected '$expected'"

  import -window root "$image"
  [[ "$(identify -format '%wx%h' "$image")" == "${width}x$height" ]] || die "wrong image size"
}

if (($#)); then
  capture "$@"
  exit
fi

mkdir -p "$out"
tmpdir="$(mktemp -d)"
export tmpdir
trap 'rm -rf "$tmpdir"' EXIT

display=100
queue() {
  echo "$1 $2 $3 $4 $5 $display"
  display=$((display + 1))
}
jobs="$tmpdir/jobs"
{
  for style in reactor modern minimal art-deco-lobby art-deco-medallions; do
    scheme=phosphor
    [[ "$style" != art-deco-* ]] || scheme=deco-noir
    queue "$style-1600x1000" "$style" "$scheme" 1600 1000
    queue "$style-1060x540" "$style" "$scheme" 1060 540
  done
  for style in art-deco-lobby art-deco-medallions; do
    for scheme in deco-emerald deco-sapphire deco-burgundy deco-ivory; do
      queue "$style-$scheme-1060x540" "$style" "$scheme" 1060 540
    done
  done
} >"$jobs"
NO_AT_BRIDGE=1 xargs -n 6 -P 4 timeout -k 5s 60s bash "$0" <"$jobs"
