#!/usr/bin/env bash
# Packs the app that `pnpm build --bundles app` made into a disk image. macOS sometimes still scans
# the temporary disk when it should be ejected ("Resource busy"), so this tries again.
# Usage: bundle-macos-dmg.sh <target>
set -euo pipefail

for attempt in 1 2 3 4 5; do
  if pnpm --filter @apps/desktop tauri bundle --bundles dmg \
    --config src-tauri/tauri.release.conf.json \
    --config '{"bundle":{"createUpdaterArtifacts":false}}' --target "$1"; then
    exit 0
  fi
  echo "Attempt $attempt failed; trying again" >&2
  sleep $((attempt * 10))
  for volume in /Volumes/dmg.* /Volumes/Sayra*; do
    [[ -d "$volume" ]] && { hdiutil detach -force "$volume" || true; }
  done
  rm -f target/"$1"/release/bundle/macos/rw.*.dmg target/"$1"/release/bundle/dmg/*.dmg
done
echo "The disk image could not be made" >&2
exit 1
