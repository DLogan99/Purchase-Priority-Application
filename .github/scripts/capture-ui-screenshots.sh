#!/usr/bin/env bash
set -euo pipefail

binary="target/x86_64-unknown-linux-gnu/release/ppa-desktop"
out="dist/ui-review"
mkdir -p "$out"
tmpdir="$(mktemp -d)"
cleanup() {
  rm -rf "$tmpdir"
}
trap cleanup EXIT

for style in reactor modern minimal; do
  data="$tmpdir/$style.ppa"
  image="$out/${style}-1600x1000.png"
  cat > "$data" <<STATE
PPA	8
weights	50	30	20
budget	25000
as_of	2026-12-31
revision	0
follow_today	true
appearance	${style}	phosphor
purchase	1	Transit%20Pass	5,0,0,0,0,0	0,0,0,0,0,0	0	true	2026-12-20	14	1	8500	-	-	-	-	-	-	-
purchase	2	Desk%20Lamp	0,0,0,0,0,0	0,4,0,0,0,0	0	true	2026-12-25	30	0	6400	-	-	-	-	-	-	-
purchase	3	Notebook	0,0,0,0,0,0	4,0,0,0,0,0	0	true	2026-12-26	5	0	1200	-	-	-	-	-	-	-
STATE

  PPA_DATA_FILE="$data" timeout 8s xvfb-run -a -s '-screen 0 1600x1000x24' \
    bash -c 'set -e; "$1" & app=$!; cleanup() { kill "$app" 2>/dev/null || true; wait "$app" 2>/dev/null || true; }; trap cleanup EXIT; sleep 3; import -window root "$2"' \
    _ "$binary" "$image"
  test -s "$image"
  test "$(identify -format '%wx%h' "$image")" = "1600x1000"
done
