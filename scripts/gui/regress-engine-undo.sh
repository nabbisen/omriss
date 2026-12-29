#!/usr/bin/env bash
# 0.18.0 D.1: after Ctrl+Z, what a save writes is what the application's undo restored.
#
#     bash scripts/gui/build-engine-undo.sh /tmp/omriss-engine-undo
#     OMRISS_BIN=/tmp/omriss-engine-undo/omriss bash scripts/gui/regress-engine-undo.sh
#
# Run it on that scratch build: on an ordinary Linux build the WebView has no undo of its own on
# Ctrl+Z, so this passes whether or not the application prevents it. Real keystrokes.
#
#   1. A JSON number: two saves, one Ctrl+Z, Ctrl+S: the file holds the first save's value.
#      (Two saves, because WebKitGTK takes back all the typing as one step: after a single save
#      its answer and the application's are the same, and the check would see nothing.)
#   2. A Markdown section, the same.
#   3. Typing not yet saved: Ctrl+Z takes it back, Ctrl+Y brings it back, Ctrl+S writes it.
#   4. Ctrl+Z in the Search box leaves the document alone.
#
# What it detects here, tried on the code before the fix with the same engine undo put in:
# steps 1 and 4 fail there; steps 2 and 3 pass there too, so they only show that the fix did
# not break a Markdown section. WebView2 itself is the owner's check.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init

j="$OMRISS_GUI_WORK/n.json"
printf '{\n  "version": 1.50\n}\n' > "$j"
m="$OMRISS_GUI_WORK/a.md"
printf '# One\n\nstart\n' > "$m"
version_is() { grep -qF "\"version\": $1" "$j" && ! grep -qF "\"version\": $1[0-9]" "$j"; }
body_is() { [ "$(python3 -I -c 'import sys; print(open(sys.argv[1], encoding="utf-8").read().rstrip("\n").split("\n\n", 1)[1])' "$m")" = "$1" ]; }
field_is() { [ "$(gui_text entry 'Number' 2>/dev/null)" = "$1" ]; }
area_ends() { case "$(gui_text entry 'Edit section text' 2>/dev/null)" in *"$1") return 0 ;; *) return 1 ;; esac; }
type_() { gui_key --delay 40 "$@"; sleep 0.6; }
save() { gui_key ctrl+s; sleep 1.2; }

echo "== 1. a JSON number"
gui_launch "$j"; sleep 1
gui_key Escape; sleep 1
gui_press button 'Number version'
gui_wait_until "version is open" field_is 1.50
gui_focus_node entry 'Number'; sleep 0.3
gui_key_retry 3 ctrl+a; sleep 0.3
type_ 2 5; save
gui_wait_until "25 is saved" version_is 25
type_ 0 0; save
gui_wait_until "2500 is saved" version_is 2500
gui_key ctrl+z; sleep 1.5
gui_wait_until "the field shows the undone value, 25" field_is 25
save
gui_check "and a save writes it: the file holds 25" version_is 25
gui_quit

echo "== 2. a Markdown section"
gui_launch "$m"
gui_wait_until "the section is open" gui_tree_has "Edit section text"
gui_focus_node entry 'Edit section text'; sleep 0.3
gui_key_retry 3 ctrl+End
type_ space A A A; save
gui_wait_until "AAA is saved" body_is "start
 AAA"
type_ space B B B; save
gui_wait_until "BBB is saved" body_is "start
 AAA BBB"
gui_key ctrl+z; sleep 1.5
gui_wait_until "the box shows the undone text" area_ends " AAA"
save
gui_check "and a save writes it" body_is "start
 AAA"

echo "== 3. typing not yet saved"
type_ space C C C
gui_key ctrl+z; sleep 1.5
gui_wait_until "Ctrl+Z took the typing back" area_ends " AAA"
gui_key ctrl+y; sleep 1.5
gui_wait_until "Ctrl+Y brought it back" area_ends " CCC"
save
gui_check "and a save writes it" body_is "start
 AAA CCC"

echo "== 4. Ctrl+Z in the Search box"
before=$(gui_sha "$m")
gui_key ctrl+f
gui_wait_until "Search is open" gui_tree_has "[entry] 'Search"
type_ x y z
gui_key ctrl+z; sleep 1.5
gui_check "the document is not marked unsaved" bash -c '! python3 -I "$0/atspi_probe.py" omriss | grep -q "Unsaved changes"' "$GUI_DIR"
gui_check "the box still ends as it did" area_ends " CCC"
save
gui_check "the file is untouched" test "$(gui_sha "$m")" = "$before"
gui_quit
echo "regress-engine-undo: done"
