#!/usr/bin/env bash
# Starts the installed package on a virtual screen and checks the path a user takes
# from the file manager: launch -> argument -> page -> PDF.js -> linked file, then a second
# launch, closing, opening it again and quitting. Runs with an archive of its own.
# Needs: xvfb openbox wmctrl xdotool imagemagick dbus
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -z "${SMOKE_SESSION:-}" ]; then
  exec env SMOKE_SESSION=1 xvfb-run -a -s "-screen 0 1360x920x24" dbus-run-session -- bash "$0"
fi

export XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME
scratch=$(mktemp -d)
XDG_DATA_HOME="$scratch/data" XDG_CONFIG_HOME="$scratch/config" XDG_CACHE_HOME="$scratch/cache"
store="$XDG_DATA_HOME/com.alorak.alpdf"
mkdir -p smoke
trap 'pkill -x alpdf || true; rm -rf "$scratch"' EXIT

node --input-type=module -e '
  import { createPdfFixture } from "./web/tests/helpers/pdf-fixtures.mjs";
  import { writeFileSync } from "node:fs";
  writeFileSync("smoke/first.pdf", createPdfFixture(3, { prefix: "FIRST" }));
  writeFileSync("smoke/second.pdf", createPdfFixture(5, { prefix: "SECOND" }));
'
node --input-type=module -e '
  import { createEpub } from "./web/tests/helpers/book-fixtures.mjs";
  import { writeFileSync, copyFileSync } from "node:fs";
  writeFileSync("smoke/book.epub", createEpub({ paragraphs: 3 }));
  copyFileSync("web/tests/fixtures/books/metinli.djvu", "smoke/scan.djvu");
'

fail() { echo "FAILED: $1"; shot failure; tail -n 20 smoke/app.log; exit 1; }
shot() { import -window root "smoke/$1.png" || true; }
# Counts dark pixels where a page of second.pdf, with its text at x, has "SECOND PAGE".
has_text() { [ "$(convert "smoke/$1.png" -crop "170x40+$2+165" +repage -colorspace Gray -threshold 50% -depth 8 gray:- | tr -d '\377' | wc -c)" -gt 50 ]; }
windows() { xdotool search --onlyvisible --name '^alpdf$' 2>/dev/null | wc -l; }
processes() { pgrep -xc alpdf || true; }
# A PDF opened from the disk stays where it is: the app keeps its path, not a copy.
# At start the app forgets paths that no workspace uses, so a path that is still
# there after a restart means its workspace stayed too.
kept() { grep -qF "/$(basename "$1")\"" "$store/linked-files.json" 2>/dev/null; }
wait_for() {
  local what=$1; shift
  for _ in $(seq 1 60); do
    if "$@"; then echo "ok: $what"; return 0; fi
    sleep 1
  done
  fail "$what"
}
window_count_is() { [ "$(windows)" = "$1" ]; }
process_count_is() { [ "$(processes)" = "$1" ]; }

grep -q '^MimeType=.*application/pdf' /usr/share/applications/alpdf.desktop || fail "PDF association"

openbox >/dev/null 2>&1 &
sleep 1
alpdf smoke/first.pdf >smoke/app.log 2>&1 &             # file launches the app
wait_for "first PDF kept" kept smoke/first.pdf
sleep 3; shot first
# A relative name from another folder reaches the running app.
(cd smoke && timeout 20 alpdf second.pdf) || fail "second launch did not end"
wait_for "second PDF kept" kept smoke/second.pdf
kept smoke/first.pdf || fail "first PDF was replaced"
sleep 3; shot second
wait_for "one process" process_count_is 1
wait_for "one window" window_count_is 1

wmctrl -c alpdf
wait_for "closing the window ends the app" process_count_is 0
alpdf >>smoke/app.log 2>&1 &
wait_for "the app opens again" window_count_is 1
wait_for "still one process" process_count_is 1
sleep 5; shot reopened
kept smoke/first.pdf && kept smoke/second.pdf || fail "the PDFs did not stay"

wmctrl -a alpdf; sleep 1
xdotool key F11; sleep 2; shot fullscreen
xdotool key F11; sleep 2

# Only for looking at: the window has a fixed place on this screen.
click() { xdotool mousemove "$1" "$2" click 1; sleep 1; }
xdotool key ctrl+o; sleep 3; shot open-dialog; wmctrl -l; xdotool key Escape; sleep 1
xdotool key ctrl+i; sleep 2; shot details; xdotool key Escape; sleep 1
# The GTK print dialog with Poppler, and the page's own file name as its title.
xdotool key ctrl+p
wait_for "the GTK print dialog opens" eval 'xdotool search --onlyvisible --name "^Print$" >/dev/null'
sleep 2; shot print-dialog; xdotool key Escape
wait_for "the print dialog closes" eval '! xdotool search --onlyvisible --name "^Print$" >/dev/null'
sleep 1
click 191 49; shot help-menu; xdotool key Down Down Return; sleep 2; shot about
xdotool key Tab Return; sleep 5; shot update-check; xdotool key Escape; sleep 1; xdotool key Escape; sleep 1
# Both pages of a pair must still show their text after they change place.
# The pointer leaves the button first: its tooltip would take the next click.
flow() { click 1242 89; xdotool mousemove 700 600; sleep 1; click 1200 "$1"; xdotool mousemove 700 600; sleep 3; }
flow 214; shot two-pages
has_text two-pages 320 || fail "page 1 is blank in the two-page view"
has_text two-pages 805 || fail "page 2 is blank in the two-page view"
flow 138; shot one-page
has_text one-page 563 || fail "page 1 is blank after the two-page view"
click 1193 89; shot zoom-menu; xdotool key Escape; sleep 1
click 69 89; click 145 792; shot language-list; xdotool type T; sleep 1; xdotool key Return; sleep 5; shot turkish
if cmp -s smoke/language-list.png smoke/turkish.png; then fail "the language list did not respond"; fi
click 69 89; click 335 792; shot theme-list; xdotool type K; sleep 1; xdotool key Return; sleep 1; shot dark-sidebar; if cmp -s smoke/theme-list.png smoke/dark-sidebar.png; then fail "the theme list did not respond"; fi; xdotool key Escape; sleep 1
click 59 49; shot dark-file-menu; xdotool key Escape; sleep 1
# Books and scans open as PDFs: the page converts them in WebKitGTK and stores
# the PDF, whose producer is "alpdf" (in UTF-16 hex; the test PDFs have none).
converted() { [ "$(grep -raoF 'FEFF0061006C007000640066' "$scratch" 2>/dev/null | wc -l)" -ge "$1" ]; }
(cd smoke && timeout 20 alpdf book.epub) || fail "EPUB launch did not end"
wait_for "the EPUB is converted and stored" converted 1
sleep 3; shot book-epub
(cd smoke && timeout 20 alpdf scan.djvu) || fail "DjVu launch did not end"
wait_for "the DjVu scan is converted and stored" converted 2
sleep 3; shot scan-djvu
xdotool key ctrl+q
wait_for "quit ends the app" process_count_is 0
