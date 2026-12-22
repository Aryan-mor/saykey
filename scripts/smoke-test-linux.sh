#!/usr/bin/env bash
# Installs the .deb, starts Saykey on a throwaway X server and presses the hotkey; then starts the
# AppImage. Usage, on a clean CI machine: xvfb-run -a dbus-run-session smoke-test-linux.sh <deb> <appimage>
# Needs openbox, picom, xdotool and imagemagick, and a 1280x800 screen. Leaves screenshots in $SHOTS.
set -euo pipefail
[[ -n "${CI:-}" ]] || { echo "Refusing to run outside CI: this installs a package and deletes settings." >&2; exit 1; }
deb=$(realpath "$1")
appimage=$(realpath "$2")
shots=${SHOTS:-shots}
mkdir -p "$shots"

fail() {
  echo "$1" >&2
  import -window root "$shots/failed.png" || true
  cat "$HOME"/.local/share/app.saykey.desktop/logs/*.log >&2 || true
  exit 1
}

wait_for_window() {
  for _ in $(seq 60); do
    xdotool search --onlyvisible --name "$1" >/dev/null 2>&1 && return 0
    sleep 0.5
  done
  return 1
}

# The bar is 480x84, centred, 16 px above the edge of the 1280x800 screen.
check_hud_place() {
  local X Y WIDTH HEIGHT
  eval "$(xdotool getwindowgeometry --shell "$2" | grep -E '^(X|Y|WIDTH|HEIGHT)=[0-9-]+$')"
  [[ "$X $Y $WIDTH $HEIGHT" == "400 700 480 84" ]] || fail "$1: the recording bar is at $X,$Y and ${WIDTH}x$HEIGHT"
}

start_and_check() {
  local name=$1
  shift
  rm -rf "$HOME/.config/Saykey"
  "$@" &
  local app=$!
  wait_for_window '^Saykey$' || fail "$name opened no window"
  sleep 5
  import -window root "$shots/$name-window.png"
  xdotool keydown Control_L keydown Super_L
  sleep 0.6
  xdotool keyup Super_L keyup Control_L
  wait_for_window '^Saykey HUD$' || fail "$name showed no recording bar after the hotkey"
  import -window root "$shots/$name-hud.png"
  local hud
  hud=$(xdotool search --onlyvisible --name '^Saykey HUD$' | head -1)
  [[ "$(xdotool getactivewindow)" != "$hud" ]] || fail "$name: the recording bar took the focus"
  check_hud_place "$name" "$hud"
  sleep 10
  kill -0 "$app" 2>/dev/null || fail "$name did not keep running"
  kill "$app"
  wait "$app" || true
  echo "$name starts, answers the hotkey and keeps running"
}

openbox &
# Draws transparent windows, as desktops do.
picom --backend xrender &
sleep 1
sudo apt-get install -y "$deb"
for file in LICENSE THIRD_PARTY_NOTICES.md; do
  dpkg -L saykey | grep -q "/$file$" || fail "$file was not installed"
done
start_and_check deb saykey
sudo apt-get remove -y saykey
chmod +x "$appimage"
start_and_check appimage "$appimage" --appimage-extract-and-run
