#!/usr/bin/env bash
# Installs an old build, offers it a newer one signed with a throwaway key and
# checks that the app replaces itself, restarts and keeps the user's PDF.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d); mkdir -p smoke
port=8123
installed=/Applications/alpdf.app
version() { plutil -extract CFBundleShortVersionString raw "$installed/Contents/Info.plist"; }
shot() {
  screencapture -x "smoke/$1.png" || true
  swift scripts/screen-text.swift "smoke/$1.png" 2>&1 | tail -1 > "smoke/$1.txt" || true
  echo "screen $1: $(cat "smoke/$1.txt")"
}

node --input-type=module -e '
  import { createPdfFixture } from "./web/tests/helpers/pdf-fixtures.mjs";
  import { writeFileSync } from "node:fs";
  writeFileSync("smoke/first.pdf", createPdfFixture(3, { prefix: "FIRST" }));
'
npx tauri signer generate --ci -p "" -w "$work/key" >/dev/null
export ALPDF_UPDATER_PUBKEY ALPDF_UPDATER_ENDPOINT="http://127.0.0.1:$port/latest.json"
ALPDF_UPDATER_PUBKEY=$(cat "$work/key.pub")
export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
TAURI_SIGNING_PRIVATE_KEY=$(cat "$work/key")
bundle=src-tauri/target/debug/bundle/macos

npx tauri build --debug --bundles app --config '{"version":"0.0.1"}'
rm -rf "$installed"; ditto "$bundle/alpdf.app" "$installed"
npx tauri build --debug --bundles app --config "$(bash scripts/updater-config.sh 9.9.9)"
cp "$bundle/alpdf.app.tar.gz" "$work/"
echo "Test release notes" > "$work/notes"
node scripts/latest-json.mjs 9.9.9 "http://127.0.0.1:$port/alpdf.app.tar.gz" "$bundle/alpdf.app.tar.gz.sig" "$work/notes" > "$work/latest.json"
rm -f "$work/key"
(cd "$work" && exec python3 -m http.server "$port" --bind 127.0.0.1 >"$work/http.log" 2>&1) &
server=$!; trap 'kill $server 2>/dev/null || true; pkill -x alpdf || true' EXIT

pkill -x alpdf || true; sleep 2
test "$(version)" = 0.0.1
open -a "$installed" smoke/first.pdf
sleep 20; shot update-offer
old=$(pgrep -x alpdf)
osascript -e 'tell application "System Events" to tell process "alpdf"' -e 'set frontmost to true' -e 'delay 1' -e 'key code 36' -e 'end tell'
for _ in $(seq 1 45); do [ "$(version)" = 9.9.9 ] && break; sleep 1; done
sleep 12; shot updated
cat "$work/http.log" | tail -4
test "$(version)" = 9.9.9
new=$(pgrep -x alpdf)
[ -n "$new" ] && [ "$new" != "$old" ] || { echo "the app did not restart"; exit 1; }
codesign --verify --deep --strict "$installed"
grep -q FIRST smoke/updated.txt || { echo "the PDF is not open after the update"; exit 1; }
echo "updated from 0.0.1 to $(version) and restarted"
