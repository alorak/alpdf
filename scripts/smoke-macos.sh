#!/usr/bin/env bash
# Starts the built app on a real Mac and checks the path a user takes from Finder:
# launch -> file event -> page -> PDF.js -> linked file. The app keeps the path, not a copy.
set -euo pipefail
cd "$(dirname "$0")/.."
app="$PWD/src-tauri/target/aarch64-apple-darwin/release/bundle/macos/alpdf.app"
linked="$HOME/Library/Application Support/com.alorak.alpdf/linked-files.json"
mkdir -p smoke

node --input-type=module -e '
  import { createPdfFixture } from "./web/tests/helpers/pdf-fixtures.mjs";
  import { writeFileSync } from "node:fs";
  writeFileSync("smoke/first.pdf", createPdfFixture(3, { prefix: "FIRST" }));
  writeFileSync("smoke/second.pdf", createPdfFixture(5, { prefix: "SECOND" }));
  import { lockedPdf } from "./web/tests/helpers/feature-fixtures.mjs";
  writeFileSync("smoke/locked.pdf", lockedPdf());
  // Blank space makes it larger than the 100 MiB WebKit reads at once; the end repeats where the index is.
  const small = createPdfFixture(2, { prefix: "LARGE" });
  const end = small.subarray(small.lastIndexOf("startxref"));
  writeFileSync("smoke/large.pdf", Buffer.concat([small, Buffer.alloc(110 * 1024 * 1024, "\n"), end]));
'
node --input-type=module -e '
  import { createEpub, createMobi } from "./web/tests/helpers/book-fixtures.mjs";
  import { writeFileSync, copyFileSync } from "node:fs";
  writeFileSync("smoke/book.epub", createEpub({ paragraphs: 3 }));
  writeFileSync("smoke/book.mobi", createMobi());
  copyFileSync("web/tests/fixtures/books/metinli.djvu", "smoke/scan.djvu");
'

codesign --verify --deep --strict "$app"
lipo -archs "$app/Contents/MacOS/alpdf"
plutil -extract CFBundleDocumentTypes json -o - "$app/Contents/Info.plist"; echo

stored() { grep -qF "/$(basename "$1")\"" "$linked" 2>/dev/null; }
shot() {
  screencapture -x "smoke/$1.png" || return 0
  swift scripts/screen-text.swift "smoke/$1.png" 2>&1 | tail -1 > "smoke/$1.txt" || true
  echo "screen $1: $(cat "smoke/$1.txt")"
}
wait_stored() {
  for _ in $(seq 1 60); do
    if stored "$1"; then echo "stored: $1"; return 0; fi
    sleep 1
  done
  echo "not stored: $1"
  shot failure
  cat "$linked" 2>/dev/null; echo
  return 1
}

open -a "$app" smoke/first.pdf          # file launches the app
wait_stored smoke/first.pdf
sleep 3; shot first
open -a "$app" smoke/second.pdf         # file reaches the running app
wait_stored smoke/second.pdf
stored smoke/first.pdf                  # and did not replace the first one
sleep 3; shot second
pgrep -x alpdf >/dev/null
# Even a forced second copy must not get a window or write to the same archive.
open -n -a "$app"; sleep 5
test "$(pgrep -x alpdf | wc -l | tr -d ' ')" = 1 || { echo "a second copy is running"; exit 1; }

# macOS may end the page process at any time; the app has to come back by itself.
pkill -f com.apple.WebKit.WebContent
sleep 8; shot recovered
grep -q SECOND smoke/recovered.txt || { echo "page did not recover"; exit 1; }

# File > Print shows the native macOS panel for the open PDF.
keys() { osascript -e 'tell application "System Events" to tell process "alpdf"' -e 'set frontmost to true' -e 'delay 1' "$@" -e 'end tell'; }
keys -e 'keystroke "p" using command down'
sleep 6; shot print
grep -qiE "Copies|Printer|Paper Size|Print" smoke/print.txt || { echo "no print panel"; exit 1; }
keys -e 'key code 53'; sleep 2

# Help > About names the project page.
keys -e 'click menu item "About" of menu 1 of menu bar item "Help" of menu bar 1'
sleep 2; shot about
grep -qi "alorak" smoke/about.txt || { echo "no About window"; exit 1; }
keys -e 'key code 53'; sleep 1

# File > PDF Details replaces the button the toolbar no longer has. A permission
# question of macOS may cover the heading, so look for a row.
keys -e 'keystroke "i" using command down'
sleep 2; shot details
grep -qi "Page count" smoke/details.txt || { echo "no PDF details"; exit 1; }
keys -e 'key code 53'; sleep 1

# Only for looking at: one file dialog, although both page and menu know ⌘O.
keys -e 'keystroke "o" using command down' || true
sleep 3; shot open-dialog; keys -e 'key code 53' || true
sleep 1

# Dark theme, full screen and back.
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to true' || true
sleep 3; shot dark
keys -e 'keystroke "f" using {control down, command down}' || true
sleep 4; shot fullscreen
# The page used to take this shortcut for its search.
if grep -qi "Search the document" smoke/fullscreen.txt; then echo "full screen shortcut opened the search"; exit 1; fi
keys -e 'keystroke "f" using {control down, command down}' || true
sleep 4; shot after-fullscreen
osascript -e 'tell application "System Events" to tell appearance preferences to set dark mode to false' || true
sleep 2

# A protected PDF asks for its password and opens with it.
open -a "$app" smoke/locked.pdf; sleep 5; shot locked
# The local network question may cover part of the heading.
grep -qiE "passwor|only remem|Open the PDF" smoke/locked.txt || { echo "no password prompt"; exit 1; }
keys -e 'keystroke "gizli-parola"' -e 'key code 36'; sleep 5; shot unlocked
grep -q SECRET smoke/unlocked.txt || { echo "protected PDF did not open"; exit 1; }
keys -e 'keystroke "p" using command down'; sleep 6; shot print-protected
grep -qiE "Copies|Printer|Paper Size|Print" smoke/print-protected.txt || { echo "no print panel for the protected PDF"; exit 1; }
keys -e 'key code 53'; sleep 2

# A PDF larger than 100 MiB opens and is stored as well.
open -a "$app" smoke/large.pdf
wait_stored smoke/large.pdf
sleep 3; shot large
grep -q LARGE smoke/large.txt || { echo "large PDF did not open"; exit 1; }

# Books and scans open as PDFs: the page converts them in WebKit.
open -a "$app" smoke/book.epub; sleep 8; shot book-epub
grep -qE "Birinci|Bölüm|madde" smoke/book-epub.txt || { echo "EPUB did not open"; exit 1; }
open -a "$app" smoke/book.mobi; sleep 8; shot book-mobi
grep -qE "MOBI|kısımdaki|Kısım|KARAYEMIS" smoke/book-mobi.txt || { echo "MOBI did not open"; exit 1; }
open -a "$app" smoke/scan.djvu; sleep 3; shot scan-djvu
grep -qiE "scan.pdf|opened as a PDF|PDF olarak" smoke/scan-djvu.txt || { echo "DjVu did not open"; exit 1; }

# Informative only: reading menus needs an accessibility permission.
osascript -e 'with timeout of 15 seconds' \
  -e 'tell application "System Events" to tell process "alpdf"' \
  -e 'click menu bar item 1 of menu bar 2' -e 'delay 1' \
  -e 'set found to name of every menu item of menu 1 of menu bar item 1 of menu bar 2' \
  -e 'key code 53' -e 'return found' -e 'end tell' -e 'end timeout' 2>&1 | sed 's/^/menu bar icon: /' || true

osascript -e 'tell application id "com.alorak.alpdf" to quit' || true
sleep 3
if pgrep -x alpdf >/dev/null; then echo "still running after quit"; exit 1; fi
open -a "$app"; sleep 8; shot relaunch
pkill -x alpdf || true
