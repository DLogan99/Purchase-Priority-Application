#!/usr/bin/env bash
# Usage: capture-slint-screenshots.sh <AppImage> <output directory>
# Takes the review screenshots and shows that the app starts in each situation listed below.
# In the software and wayland cases it also shows that each style is drawn and its shortcuts work.
# Each capture re-runs this script as: <tools directory> <output directory> <case> <style> <size> <display>
# What differs between the styles, such as the keys for their forms, is in desktop/ui/<style>/capture.sh.
# Everything is driven by the keyboard, in a namespace without any network.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
demo="$here/../../desktop/demo.ppa"

if (($# == 2)); then
  appimage="$(realpath "$1")"
  mkdir -p "$2"
  out="$(realpath "$2")"
  tools="$(mktemp -d)"
  trap 'rm -rf "$tools"' EXIT
  cp "$appimage" "$tools/app.AppImage"
  (cd "$tools" && ./app.AppImage --appimage-extract >/dev/null)

  # Stand-ins for missing libraries and broken graphics drivers. The drivers pass everything else
  # on to the real library.
  libraries=/usr/lib/x86_64-linux-gnu
  mkdir "$tools"/{missing,crash,fail,teardown,keyboard}
  for name in libGL.so.1 libGL.so libEGL.so.1 libEGL.so; do echo "not a library" >"$tools/missing/$name"; done
  echo "not a library" >"$tools/keyboard/libxkbcommon-x11.so.0"
  stand_in() {
    cp -L "$libraries/$2" "$tools/$1/real-$2"
    patchelf --set-soname "real-$2" "$tools/$1/real-$2"
    gcc -shared -fPIC -x c - -x none -o "$tools/$1/$2" \
      -Wl,--no-as-needed "$tools/$1/real-$2" -Wl,-rpath,"$tools/$1"
  }
  echo 'void abort(void); void glXSwapBuffers(void *d, unsigned long w) { abort(); }' | stand_in crash libGL.so.1
  echo 'static int failed;
    unsigned eglSwapBuffers(void *d, void *s) { failed = 1; return 0; }
    int eglGetError(void) { return failed ? 0x300D : 0x3000; }' | stand_in fail libEGL.so.1
  echo '#include <unistd.h>
    void abort(void);
    unsigned eglDestroyContext(void *d, void *c) { write(2, "driver crash\n", 13); abort(); }' | stand_in teardown libEGL.so.1

  # Stand-in for the file chooser, which answers with the path in the file "chosen", after the seconds in "wait".
  mkdir "$tools/bin"
  cat >"$tools/bin/zenity" <<'ZENITY'
#!/bin/sh
echo "$*" >>"$TMPDIR/zenity"
env >"$TMPDIR/zenity-env"
sleep "$(cat "$TMPDIR/wait" 2>/dev/null || echo 0)"
cat "$TMPDIR/chosen"
ZENITY
  chmod +x "$tools/bin/zenity"

  display=120
  while read -r line; do
    # shellcheck disable=SC2086
    echo "$tools" "$out" $line $display
    display=$((display + 1))
  done <<'CASES' | NO_AT_BRIDGE=1 xargs -n 6 -P 6 bash -c '
    capture() { timeout -k 5s 100s unshare --user --map-root-user --net bash "$0" "$@"; }
    capture "$@" && exit
    (($? == 75)) || exit 1
    echo "$3 $4 $5: RETRY, because weston crashed, not the app. This is the only retry."
    capture "$@"' "$0"
screens reactor 1600x1000
screens deco 1600x1000
screens reactor 1060x540
screens deco 1060x540
software reactor 1600x1000
software deco 1600x1000
first-start reactor 1060x540
wayland reactor 1600x1000
wayland deco 1600x1000
opengl-missing reactor 1060x540
opengl-crashes reactor 1060x540
opengl-fails-wayland reactor 1600x1000
wayland-unreachable reactor 1060x540
crash-on-close-wayland reactor 1600x1000
crash-later reactor 1060x540
keyboard-library-missing reactor 1060x540
damaged-register reactor 1060x540
schemes reactor 1060x540
schemes deco 1060x540
actions reactor 1060x540
actions deco 1060x540
actions reactor 1600x1000
actions deco 1600x1000
search reactor 1060x540
search deco 1060x540
search reactor 1600x1000
search deco 1600x1000
files reactor 1060x540
files deco 1060x540
no-items reactor 1060x540
no-items deco 1060x540
many-items reactor 1600x1000
many-items deco 1600x1000
failed-save reactor 1060x540
failed-save deco 1060x540
close-unsaved-wayland reactor 1600x1000
close-unsaved-wayland deco 1600x1000
reload-shorter reactor 1060x540
reload-shorter deco 1060x540
no-display reactor 1060x540
CASES
  exit
fi

tools=$1 out=$2 case=$3 style=$4 size=$5
# shellcheck source=/dev/null
source "$here/../../desktop/ui/$style/capture.sh"
width=${size%x*} height=${size#*x}
export DISPLAY=":$6"
tmpdir="$(mktemp -d)"
log="$tmpdir/log"
xserver="" compositor="" app=""
# Stop a process and all that it started, such as the app inside the AppImage, and wait until every
# one of them is gone. Each was started with setsid, so its process group has its number.
stop_group() {
  [[ -n "$1" ]] || return 0
  kill -- "-$1" 2>/dev/null || true
  for try in {1..100}; do
    kill -0 -- "-$1" 2>/dev/null || return 0
    ((try != 50)) || kill -KILL -- "-$1" 2>/dev/null || true
    sleep 0.1
  done
  echo "$case $style $size: these did not stop: $(pgrep -g "$1" -a)" >&2
}
# The weston of Ubuntu 22.04 sometimes crashes by itself (#94), and then the app cannot go on. Only
# that ends with status 75, which means "try once more". It must already have happened before
# anything is stopped here, and nothing else may be wrong with the app.
weston_crashed() {
  local status=0
  [[ -n "$compositor" ]] || return 1
  # Writing its core dump takes a moment.
  for try in {1..30}; do
    kill -0 "$compositor" 2>/dev/null || break
    sleep 0.1
  done
  if kill -0 "$compositor" 2>/dev/null; then return 1; fi
  wait "$compositor" 2>/dev/null || status=$?
  # Killed by an illegal instruction, trap, abort, bus error, arithmetic error or segmentation fault.
  [[ "$status" =~ ^(132|133|134|135|136|139)$ ]] && ! app_failed
}
# Whether the log of the app shows a panic, or any failure but the lost connection to weston.
app_failed() {
  local lost='stopped with .* on wayland: Error running winit event loop: Exit Failure: [0-9]+$'
  grep -q "panicked at" "$log" ||
    grep -E "^ppa-desktop: (stopped with|could not run)" "$log" | grep -Evq "$lost"
}
stop() {
  local status=$?
  if ((status)) && weston_crashed; then status=75; fi
  stop_group "$app"
  stop_group "$compositor"
  if [[ -n "$xserver" ]]; then
    kill "$xserver" 2>/dev/null || true
    wait "$xserver" 2>/dev/null || true
  fi
  rm -rf "$tmpdir"
  exit "$status"
}
trap stop EXIT
die() {
  echo "$case $style $size: $1" >&2
  cat "$log" "$tmpdir/compositor" >&2 2>/dev/null || true
  exit 1
}
if (exec 3<>/dev/tcp/1.1.1.1/443) 2>/dev/null; then die "the network is reachable"; fi

# No variable of the host reaches the app: HOME is empty, and only the cases below set more.
export HOME="$tmpdir/home" TMPDIR="$tmpdir" XDG_RUNTIME_DIR="$tmpdir/run"
unset XDG_DATA_HOME PPA_DATA_FILE SLINT_BACKEND WAYLAND_DISPLAY
# No desktop services, so the app has to fall back to the stand-in file chooser.
export DBUS_SESSION_BUS_ADDRESS="unix:path=$tmpdir/no-bus" PATH="$tools/bin:$PATH"
mkdir -m 700 "$HOME" "$XDG_RUNTIME_DIR"
register="$HOME/.local/share/ppa/state.ppa"
mkdir -p "$(dirname "$register")"
sed "s/^appearance\t.*/appearance\t$saved_style\t${schemes[0]}/" "$demo" >"$register"
export APPDIR="$tools/squashfs-root"
run=("$APPDIR/AppRun")
system=x11 renderer=winit-femtovg
# The AppImage itself, not its extracted files.
packaged=(env APPIMAGE_EXTRACT_AND_RUN=1 "$tools/app.AppImage")
case "$case" in
  software) export SLINT_BACKEND=winit-software; run=("${packaged[@]}"); renderer=winit-software ;;
  first-start) rm -r "$HOME/.local"; run=("${packaged[@]}") ;;
  wayland) run=("${packaged[@]}"); system=wayland ;;
  opengl-missing) run=(env LD_LIBRARY_PATH="$tools/missing" "${run[@]}"); renderer=winit-software ;;
  opengl-crashes) run=(env LD_LIBRARY_PATH="$tools/crash" "${run[@]}"); renderer=winit-software ;;
  opengl-fails-wayland) run=(env LD_LIBRARY_PATH="$tools/fail" "${run[@]}"); system=wayland renderer=winit-software ;;
  crash-on-close-wayland) run=(env LD_LIBRARY_PATH="$tools/teardown" "${run[@]}"); system=wayland ;;
  wayland-unreachable) run=(env WAYLAND_DISPLAY=missing "${run[@]}"); renderer=winit-software ;;
  # The file chooser must not inherit the keyboard libraries of the AppImage.
  keyboard-library-missing | files) run=(env LD_LIBRARY_PATH="$tools/keyboard" "${run[@]}") ;;
  damaged-register) echo "not a register" >"$register" ;;
  no-items) sed -i '/^purchase\t/d' "$register" ;;
  many-items)
    awk -F '\t' -v OFS='\t' '
      /^next_id\t/ { $2 = 501 }
      !/^purchase\t/ { print; next }
      { item[n++] = $0 }
      END { for (i = 0; i < 500; i++) { $0 = item[i % n]; $2 = i + 1; $3 = $3 " " (i + 1); print } }
    ' "$register" >"$tmpdir/many"
    mv "$tmpdir/many" "$register"
    ;;
  close-unsaved-wayland) system=wayland; touch "$(dirname "$register")/.state.ppa.lock" ;;
  failed-save) touch "$(dirname "$register")/.state.ppa.lock" ;;
esac

if [[ "$case" == no-display ]]; then
  unset DISPLAY
  if "${run[@]}" >"$log" 2>&1; then die "it reported success"; fi
  grep -q "could not start" "$log" || die "it did not say why"
  echo "$case: $(tail -n 1 "$log")"
  exit
fi

[[ ! -e "/tmp/.X$6-lock" ]] || die "display $DISPLAY is already in use"
Xvfb "$DISPLAY" -screen 0 "${size}x24" -nolisten tcp -noreset >"$log" 2>&1 &
xserver=$!
for _ in {1..100}; do
  xdotool getmouselocation >/dev/null 2>&1 && break
  sleep 0.1
done
xdotool getmouselocation >/dev/null 2>&1 || die "Xvfb not ready"

window() {
  for _ in {1..150}; do
    wid=$(xdotool search --onlyvisible "$1" "$2" 2>/dev/null | head -n 1) || true
    [[ -n "$wid" ]] && break
    sleep 0.1
  done
  [[ -n "$wid" ]] || die "no window with $1 $2 appeared"
  # There is no window manager, so place, size and focus the window directly.
  xdotool windowmove "$wid" 0 0 windowsize "$wid" "$width" "$height"
  sleep 1
  xdotool windowfocus "$wid" mousemove "$((width - 1))" "$((height - 1))"
}
if [[ "$system" == wayland ]]; then
  # A Wayland compositor that draws into the X server.
  setsid weston --backend=x11-backend.so --use-pixman --width="$width" --height="$height" \
    --socket=wayland-ppa --idle-time=0 >>"$tmpdir/compositor" 2>&1 &
  compositor=$!
  window --class '^Weston Compositor'
  run=(env WAYLAND_DISPLAY=wayland-ppa "${run[@]}")
fi

setsid "${run[@]}" >>"$log" 2>&1 &
app=$!
# The app writes this line only once its window has worked for a second.
for _ in {1..300}; do
  grep -q "^ppa-desktop .*window system" "$log" && break
  kill -0 "$app" 2>/dev/null || die "application exited early"
  sleep 0.1
done
grep -q "^ppa-desktop .*window system $system, renderer $renderer$" "$log" || die "expected $system with $renderer"
echo "$case $style $size: $(grep "window system" "$log")"
if [[ "$system" == x11 ]]; then window --name '^Purchase Priority'; fi

keys() { xdotool key --delay 60 "$@"; }
write() { xdotool type --delay 40 "$1"; }
shoot() {
  sleep 1
  kill -0 "$app" 2>/dev/null || die "application exited early"
  import -window root "$out/$1-$size.png"
}
# Choose an entry of the menu with the arrow keys.
menu() { keys "$@" Return; }
open_menu() { keys F10; menu "$@"; }
# The close button that the app draws itself on Wayland. This Weston only follows relative movement,
# so start from the corner, where both pointers agree.
close_button() {
  xdotool mousemove 0 0
  sleep 1
  xdotool mousemove 1384 220
  sleep 1
  xdotool click 1
}
ended() {
  for _ in {1..150}; do
    kill -0 "$app" 2>/dev/null || return 0
    sleep 0.1
  done
  import -window root "$out/problem-$case.png"
  die "the app is still running"
}

# Waits up to ten seconds for a command to succeed, and otherwise fails with the message $1.
await() {
  local message="$1" end=$((SECONDS + 10))
  shift
  until "$@"; do
    if ((SECONDS >= end)); then
      import -window root "$out/problem-$case-$style.png"
      die "$message"
    fi
    sleep 0.1
  done
}
snapshot() { import -window root "$tmpdir/$1.png"; }
# Whether more than a text cursor or the compositor's clock, or no more than that, differs from
# the snapshot $1.
differing() {
  snapshot now
  { compare -metric AE "$tmpdir/$1.png" "$tmpdir/now.png" null: 2>&1 || true; } | awk '{print int($1)}'
}
changed() { (($(differing "$1") > 20000)); }
same() { (($(differing "$1") < 2000)); }
# Each style has a large area close to a colour of its own. Some of the other style's schemes have a
# colour close to it too, so the other style's colour must also cover little of the screen.
area() {
  convert "$tmpdir/now.png" -fuzz 2% -fill '#FF00FF' -opaque "$1" -depth 8 -format %c histogram:info:- |
    awk '/#FF00FF/ {n += $1} END {print n + 0}'
}
drawn() {
  local colour=$reactor_colour other=$deco_colour
  [[ "$style" == reactor ]] || { colour=$deco_colour other=$reactor_colour; }
  snapshot now
  (($(area "$colour") > 30000 && $(area "$other") < 10000))
}
reactor_colour='#141D13' deco_colour='#112A22'
revision() { awk '$1 == "revision" {print $2}' "$register"; }
saved_since() { [[ "$(revision)" != "$1" ]]; }
purchases() { grep -c ^purchase "$register"; }

# A snapshot $1 to compare with, once the screen has stopped changing. The app saves before it draws
# the result, and drawing can be slow without OpenGL.
settled() {
  snapshot "$1"
  sleep 0.5
  same "$1"
}
look() { await "$2: the screen did not settle first" settled "$1"; }
about_open() { changed menu && changed register; }

# Every shortcut, each with a result that only it can give. Nearly all end in a save, which always
# changes the revision in the register file. The register is put back at the end.
check_shortcuts() {
  local before count
  await "the register of the $style style was not drawn" drawn
  cp "$register" "$tmpdir/original"
  count=$(purchases)

  before=$(revision)
  keys ctrl+s
  await "Ctrl+S did not save the register" saved_since "$before"

  look register Ctrl+N
  keys ctrl+n
  await "Ctrl+N did not open the Add form" changed register
  write "shortcut-added"
  look form Ctrl+S
  keys ctrl+s
  await "Ctrl+S did not save the new purchase" grep -q "shortcut-added" "$register"
  await "Ctrl+S did not close the Add form" changed form
  (($(purchases) == count + 1)) || die "Ctrl+N did not add one purchase"

  # The new purchase is selected.
  look register Ctrl+E
  keys ctrl+e
  await "Ctrl+E did not open the Edit form" changed register
  write "revised"
  look form Ctrl+S
  before=$(revision)
  keys ctrl+s
  await "Ctrl+S did not save the edit" saved_since "$before"
  await "Ctrl+S did not close the Edit form" changed form
  grep -Eq "shortcut-added.*revised|revised.*shortcut-added" "$register" && (($(purchases) == count + 1)) ||
    die "Ctrl+E did not edit the selected purchase"

  # A change from outside, which a save would overwrite unless it was loaded first.
  sed -i 's/^budget\t.*/budget\t777700/' "$register"
  before=$(revision)
  keys ctrl+r ctrl+s
  await "Ctrl+S did not save after Ctrl+R" saved_since "$before"
  grep -q "^budget[[:space:]]777700$" "$register" || die "Ctrl+R did not load the changed register"

  # Save is next to the first entry of the menu.
  look register F10
  keys F10
  await "F10 did not open the menu" changed register
  look menu F10
  before=$(revision)
  keys Right Return
  await "F10 did not open a menu that can save" saved_since "$before"
  await "F10: the menu did not close after Save" changed menu

  # The About screen, first from the menu, then with its own key. Escape leaves it.
  look register F10
  keys F10
  await "F10 did not open the menu again" changed register
  look menu F10
  keys Down Down Right Right Return
  await "F10 did not open a menu with About" about_open
  look about F1
  keys Escape
  await "Escape did not leave the About screen" same register
  keys F1
  await "F1 did not open the About screen" same about
  keys Escape
  await "Escape did not leave the About screen after F1" same register

  # If Escape leaves the form open, Ctrl+S adds what was typed.
  keys ctrl+n
  await "Ctrl+N did not open the Add form again" changed register
  write "shortcut-cancelled"
  before=$(revision)
  keys Escape ctrl+s
  await "Ctrl+S did not save after Escape" saved_since "$before"
  if grep -q "shortcut-cancelled" "$register"; then die "Escape did not close the Add form"; fi

  cp "$tmpdir/original" "$register"
  keys ctrl+r
  echo "$case $style $size: Ctrl+N, Ctrl+E, Ctrl+S, Ctrl+R, F1, F10 and Escape work"
}

case "$case" in
  screens | software | wayland)
    prefix="$style"
    [[ "$case" == screens ]] || prefix="$case-$style"
    shoot "$prefix-register"
    [[ "$case" == screens ]] || check_shortcuts
    keys ctrl+n
    add_form "$prefix"
    keys Escape
    keys F1
    shoot "$prefix-about"
    ;;
  failed-save)
    keys ctrl+n
    write "Bicycle repair kit"
    keys ctrl+s
    shoot "failed-save-$style"
    keys Return
    rm "$(dirname "$register")/.state.ppa.lock"
    keys ctrl+s
    shoot "failed-save-$style-retried"
    grep -q "Bicycle repair kit" "$register" || die "the second try did not save"
    ;;
  actions)
    keys F10
    shoot "$style-menu"
    menu Right Right; shoot "$style-sort"
    keys Down Right Return Escape
    open_menu Down Right Right; shoot "$style-settings"
    keys Tab Tab; write "x"; keys ctrl+s
    shoot "$style-settings-invalid"
    keys Escape
    open_menu Down Down Down; shoot "$style-details"
    keys Escape ctrl+e; shoot "$style-edit"
    keys Escape
    open_menu Down Down; shoot "$style-remove"
    keys Right Return
    shoot "$style-removed"
    [[ "$(grep -c ^purchase "$register")" == 14 ]] || die "the purchase was not removed"
    # The other style, then back to the saved name of this one.
    open_menu Down Right Right
    if [[ "$style" == deco ]]; then keys Up; else keys Down; fi
    keys ctrl+s
    sleep 1
    other=$([[ "$style" == deco ]] && echo reactor || echo art-deco-lobby)
    grep -q "^appearance[[:space:]]$other[[:space:]]" "$register" || die "the style was not saved"
    ;;
  search)
    cp "$register" "$tmpdir/original"
    keys ctrl+r
    look register Ctrl+F
    keys ctrl+f
    write "zzqq"
    shoot "$style-search-nothing"
    keys ctrl+f
    write "des"
    shoot "$style-search"
    cmp "$tmpdir/original" "$register" || die "searching changed the register"
    # It finds two items, neither of them first in the register. The best match is selected, and the
    # one after it is also the last one.
    keys ctrl+e
    write "first "
    keys ctrl+s
    await "the best match was not selected" grep -q "first Standing desk" "$register"
    look results Return
    keys Return Home Right ctrl+e
    write "second "
    keys ctrl+s
    await "the second result was not the right one" grep -q "second Desk lamp" "$register"
    look results End
    keys End ctrl+e
    write "last "
    keys ctrl+s
    await "the search did not find two items" grep -q "last second Desk lamp" "$register"
    look results Escape
    # Escape brings back every item.
    cp "$tmpdir/original" "$register"
    keys Escape Home ctrl+r
    await "Escape did not end the search" same register
    ;;
  files)
    csv="$tmpdir/my backup.csv"
    echo "$csv" >"$tmpdir/chosen"
    # Hold Return while the file chooser is open. That must not answer "Stop waiting".
    echo 2 >"$tmpdir/wait"
    keys F10 Down Right
    xdotool keydown Return
    sleep 1.5
    xdotool keyup Return
    sleep 1
    shoot "$style-exported"
    grep -q "Winter tyres" "$csv" || die "the register was not exported"
    grep -q -- "--confirm-overwrite" "$tmpdir/zenity" || die "the file chooser does not ask before overwriting"
    if grep -E "^(LD_LIBRARY_PATH|PPA_SLINT)" "$tmpdir/zenity-env"; then die "a helper inherited this"; fi
    # Now stop waiting. The file that still comes is not written, and the app says so.
    rm "$csv"
    open_menu Down Right
    sleep 1
    keys Return
    sleep 2
    shoot "$style-stopped-waiting"
    [[ ! -e "$csv" ]] || die "it exported after the user stopped waiting"
    keys Return
    rm "$tmpdir/wait"
    open_menu Down Right
    sleep 1
    open_menu Down Down
    sleep 1
    keys Right Return
    sleep 1
    [[ "$(grep -c ^purchase "$register")" == 14 ]] || die "the purchase was not removed"
    open_menu Down Down Right
    shoot "$style-restore"
    keys Right Return
    sleep 1
    [[ "$(grep -c ^purchase "$register")" == 15 ]] || die "the backup was not restored"
    # An export never replaces the register itself.
    cp "$register" "$tmpdir/before"
    echo "$register" >"$tmpdir/chosen"
    open_menu Down Right
    shoot "$style-export-refused"
    cmp "$tmpdir/before" "$register" || die "the export replaced the register"
    ;;
  no-items)
    shoot "$style-no-items"
    keys ctrl+e
    shoot "$style-no-selection"
    ;;
  many-items)
    write "winter tyres 496"
    shoot "$style-500-items"
    ;;
  close-unsaved-wayland)
    keys ctrl+n
    write "Bicycle repair kit"
    keys ctrl+s
    sleep 1
    keys Return ctrl+n
    write "Spare tube"
    close_button
    # This Weston gives the keyboard to the title bar that was clicked, so click the dialog itself.
    xdotool mousemove 640 500
    sleep 1
    xdotool click 1
    # Discard the form. The same keys again come too early to discard the unsaved purchase as well.
    xdotool key --delay 20 Right Return Right Return
    shoot "$style-close-unsaved"
    rm "$(dirname "$register")/.state.ppa.lock"
    keys Right Return
    ended
    wait "$app" || die "closing counted as a failure"
    app=""
    grep -q "Bicycle repair kit" "$register" || die "the change was not saved"
    ;;
  crash-on-close-wayland)
    shoot "startup-$case"
    close_button
    ended
    wait "$app" || die "closing counted as a failure"
    app=""
    grep -q "driver crash" "$log" || die "the driver did not crash"
    [[ "$(grep -c "window system" "$log")" == 1 ]] || die "the app opened again"
    ;;
  crash-later)
    kill -ABRT "$(pgrep -P "$app")"
    window --name '^Purchase Priority stopped$'
    shoot "startup-$case"
    keys Return
    ended
    if wait "$app"; then die "it reported success"; fi
    app=""
    ;;
  reload-shorter)
    # Scroll away from the selected first item, then reload a register with three items.
    xdotool mousemove 400 300 click --repeat 30 --delay 30 5
    sed -i '11,$d' "$register"
    keys ctrl+r
    shoot "$case-$style"
    ;;
  schemes)
    for scheme in "${schemes[@]:1}"; do
      sed -i "s/^appearance\t.*/appearance\t$saved_style\t$scheme/" "$register"
      keys ctrl+r
      shoot "$style-$scheme-register"
      keys F10
      shoot "$style-$scheme-menu"
      keys Escape
    done
    # Pick the scheme before the last one. Then picking the same style again must keep that choice.
    open_menu Down Right Right
    keys Tab Up shift+Tab
    if [[ "$style" == deco ]]; then keys Down; else keys Up; fi
    shoot "$style-same-style"
    keys ctrl+s
    sleep 1
    grep -q "^appearance[[:space:]]$saved_style[[:space:]]${schemes[-2]}$" "$register" || die "the scheme was not kept"
    ;;
  damaged-register)
    shoot "startup-$case"
    [[ "$(cat "$register")" == "not a register" ]] || die "the damaged register was changed"
    keys Return
    ended
    if wait "$app"; then die "it reported success"; fi
    app=""
    ;;
  first-start)
    shoot "startup-$case"
    [[ ! -e "$HOME/.local/share/ppa" ]] || die "the first start wrote something"
    ;;
  *) shoot "startup-$case" ;;
esac
