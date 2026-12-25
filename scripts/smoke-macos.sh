#!/usr/bin/env bash
# Starts the built app on a real Mac and checks the path a user takes from Finder:
# launch -> file event -> page -> PDF.js -> IndexedDB. The stored bytes must match.
set -euo pipefail
cd "$(dirname "$0")/.."
app="$PWD/src-tauri/target/universal-apple-darwin/release/bundle/macos/alpdf.app"
store="$HOME/Library/WebKit/com.alorak.alpdf"
mkdir -p smoke

node --input-type=module -e '
  import { createPdfFixture } from "./web/tests/helpers/pdf-fixtures.mjs";
  import { writeFileSync } from "node:fs";
  writeFileSync("smoke/first.pdf", createPdfFixture(3, { prefix: "FIRST" }));
  writeFileSync("smoke/second.pdf", createPdfFixture(5, { prefix: "SECOND" }));
'

codesign --verify --deep --strict "$app"
lipo -archs "$app/Contents/MacOS/alpdf"
plutil -extract CFBundleDocumentTypes json -o - "$app/Contents/Info.plist"; echo

stored() {
  local want
  want=$(shasum -a 256 "$1" | cut -d" " -f1)
  find "$store" "$HOME/Library/Containers/com.alorak.alpdf" -name "*.blob" -exec shasum -a 256 {} + 2>/dev/null | grep -q "$want"
}
wait_stored() {
  for _ in $(seq 1 60); do
    if stored "$1"; then echo "stored: $1"; return 0; fi
    sleep 1
  done
  echo "not stored: $1"
  screencapture -x "smoke/failure.png" || true
  find "$store" -type f 2>/dev/null | head -40
  return 1
}

open -a "$app" smoke/first.pdf          # file launches the app
wait_stored smoke/first.pdf
sleep 3; screencapture -x smoke/first.png || true
open -a "$app" smoke/second.pdf         # file reaches the running app
wait_stored smoke/second.pdf
stored smoke/first.pdf                  # and did not replace the first one
sleep 3; screencapture -x smoke/second.png || true
pgrep -x alpdf >/dev/null
osascript -e 'tell application id "com.alorak.alpdf" to quit' || true
sleep 3
if pgrep -x alpdf >/dev/null; then echo "still running after quit"; exit 1; fi
open -a "$app"; sleep 8; screencapture -x smoke/relaunch.png || true
pkill -x alpdf || true
