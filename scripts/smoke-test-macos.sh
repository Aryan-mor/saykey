#!/usr/bin/env bash
# Installs Saykey from the disk image, checks its signature and both architectures, and starts it.
# Usage, on a clean CI machine: smoke-test-macos.sh <dmg>
set -euo pipefail
[[ -n "${CI:-}" ]] || { echo "Refusing to run outside CI: this replaces your own Saykey." >&2; exit 1; }
shots=${SHOTS:-shots}
mkdir -p "$shots"

volume=$(hdiutil attach -nobrowse -readonly "$1" | grep -o '/Volumes/.*' | head -1)
cp -R "$volume/Saykey.app" /Applications/
hdiutil detach "$volume"

app=/Applications/Saykey.app
codesign --verify --deep --strict --verbose=2 "$app"
lipo "$app/Contents/MacOS/saykey" -verify_arch arm64 x86_64
for file in LICENSE THIRD_PARTY_NOTICES.md; do
  [[ -f "$app/Contents/Resources/$file" ]] || { echo "$file is missing" >&2; exit 1; }
done
/usr/libexec/PlistBuddy -c 'Print :NSMicrophoneUsageDescription' "$app/Contents/Info.plist"

open "$app"
sleep 15
screencapture -x "$shots/macos-window.png" || true
sleep 5
cat "$HOME"/Library/Logs/app.saykey.desktop/*.log || true
pgrep -x saykey >/dev/null || { echo "Saykey did not keep running" >&2; exit 1; }
pkill -x saykey
rm -rf "$app"
echo "Installed, started and removed"
