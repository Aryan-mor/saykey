#!/usr/bin/env bash
# Tests hotkey, clipboard and typing on the X server in $DISPLAY, which should be a throwaway one:
#   xvfb-run -a ./scripts/test-x11.sh
# Needs openbox, xclip, xdotool and zenity.
set -euo pipefail

openbox &
wm=$!
trap 'kill "$wm"' EXIT
sleep 1
cargo test -p saykey-platform --test x11 -- --ignored --test-threads=1
