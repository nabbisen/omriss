#!/usr/bin/env bash
# RELEASE_CHECKLIST.md's "Reduced Run for a CI-Covered Platform", checks A to G and I, on Linux, with real
# input: xdotool into the WebView, wtype into the native Open dialog, AT-SPI to read what is on screen.
# Check H (Japanese Windows) and check J (scripts/gui/regress-large-input.sh) are not here; the Linux variant
# of H is run at the end and labelled as such.
#
#     bash scripts/gui/reduced-run.sh                (OMRISS_BIN names the build; default target/release/omriss)
#
# It works on COPIES of the tracked fixtures in $OMRISS_GUI_WORK/rr, and checks at the end that the tracked
# originals were never touched. It prints one `RESULT` line per check, and keeps a screenshot of each in
# $OMRISS_GUI_EVIDENCE (the omriss window only: the file chooser is never captured, it shows the user's folders).
#
# A check that fails aborts the run (a finding; this script does not fix anything). Check D is a RECORD of
# what happened, as the checklist says, not a pass or fail.
#
# The native file dialog is the xdg portal's (GNOME Files here). Ctrl+L opens its location bar and the typed
# path is committed with Return, twice if the first only accepts the completion. If no portal chooser opens
# the script says so and stops: it does not fall back to the command line, because B and E exist to prove the dialog.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

FIX="$GUI_REPO/crates/core/tests/fixtures"
RR="$OMRISS_GUI_WORK/rr"
gui_init
rm -rf "$RR"; mkdir -p "$RR"
cp "$FIX/academic-paper.md" "$FIX/structured-sample.json" "$FIX/html_content.md" "$RR/"
baseline=$(cd "$FIX" && sha256sum academic-paper.md structured-sample.json html_content.md)
# The hand-made file of check I: the markup the checklist names, including the payload that would change the title.
cat > "$RR/raw-html.md" <<'MD'
# Raw HTML

<b>bold</b>

<table><tr><td>cell</td></tr></table>

<img src=x onerror="document.title='XSS'">

[a link](javascript:alert(1))
MD

result() { printf 'RESULT %-3s %-5s %s\n' "$1" "$2" "$3"; }
title_of_window() { niri msg --json windows | python3 -I -c 'import json,sys; ids=sys.argv[1]; print(next((w["title"] for w in json.load(sys.stdin) if str(w["id"])==ids), ""))' "$GUI_NIRI_ID"; }
count_of() { gui_tree | grep -c -F -- "$1" || true; }
file_has() { python3 -I -c 'import sys; sys.exit(0 if sys.argv[2] in open(sys.argv[1], encoding="utf-8").read() else 1)' "$1" "$2"; }
# only_added FILE ORIGINAL NEEDLE — every difference from the original is a line containing NEEDLE (an insertion or a one-line edit).
only_edit_is() {
  python3 -I - "$1" "$2" "$3" <<'PY'
import difflib, sys
now = open(sys.argv[1], encoding="utf-8", newline="").read().splitlines(keepends=True)
was = open(sys.argv[2], encoding="utf-8", newline="").read().splitlines(keepends=True)
needle = sys.argv[3]
changed = [(t, a, b) for t, i1, i2, j1, j2 in difflib.SequenceMatcher(None, was, now, autojunk=False).get_opcodes() if t != "equal" for a, b in [(was[i1:i2], now[j1:j2])]]
ok = bool(changed) and all(any(needle in line for line in b) for _, a, b in changed) and sum(len(a) for _, a, _ in changed) <= 1
for t, a, b in changed:
    print(f"    {t}: {a!r} -> {b!r}")
sys.exit(0 if ok else 1)
PY
}

# open_via_dialog FILE TITLE-PART — Ctrl+O, type the path into the portal chooser, wait for the window title.
open_via_dialog() {
  local path=$1 want=$2 fid=""
  gui_key ctrl+o
  for _ in $(seq 60); do
    fid=$(niri msg --json windows | python3 -I -c 'import json,sys; ids=[w["id"] for w in json.load(sys.stdin) if w["title"]=="Files" and w["is_focused"]]; print(ids[0] if ids else "")')
    [ -n "$fid" ] && break; sleep 0.25
  done
  [ -n "$fid" ] || gui_abort "Ctrl+O opened no file chooser window (a portal is needed; see this script's header)"
  sleep 1
  wtype -M ctrl l -m ctrl; sleep 0.7
  wtype "$path"; sleep 0.7
  wtype -k Return
  local tries=0
  until [[ "$(title_of_window)" == *"$want"* ]]; do
    tries=$((tries + 1))
    [ "$tries" -ne 12 ] || { wtype -k Return; }   # the first Return accepted the completion only
    [ "$tries" -lt 80 ] || gui_abort "the chooser did not open $path (title now: $(title_of_window))"
    sleep 0.25
  done
  gui_log "opened through the real file dialog: $path"
}

echo "== A: launch"
gui_launch
gui_check "the toolbar is there" gui_tree_has "[tool bar]"
gui_check "the Welcome screen is there (the Writing Area says how to open a file)" gui_tree_has "[landmark] 'Writing Area'"
gui_check "the Document Map stays empty until a file is open: it is not in the tree" bash -c '! python3 -I "$0/atspi_probe.py" omriss | grep -qF "[landmark] '"'"'Document Map'"'"'"' "$GUI_DIR"
gui_shot A-launch
result A pass "toolbar and Welcome screen; no Document Map until a file is open (RFC-048)"

echo "== B: Ctrl+O, academic-paper.md, through the dialog"
open_via_dialog "$RR/academic-paper.md" "academic-paper.md"
# The landmark, not the words: the buttons that hide and show it have them too (RFC-087).
gui_wait_until "the Document Map is there" gui_tree_has "[landmark] 'Document Map'"
# In the map itself, not anywhere on the page: the Writing Area's cards have these names too,
# and hid a collapsed map from this check until 0.18.0 (D.3).
map_lists() { gui_tree | awk "/\[landmark\] 'Document Map'/{m=1;next} /\[landmark\]/{m=0} m" | grep -qF -- "$1"; }
gui_wait_until "the Document Map lists the sections under the title" map_lists "Abstract"
gui_shot B-opened
result B pass "opened through the native dialog; the Document Map lists the sections"

echo "== C: edit a section, Ctrl+S"
gui_press button 'Abstract'
gui_wait_until "the Abstract is open for editing" gui_tree_has "Edit section text"
gui_focus_node entry 'Edit section text'
gui_key --delay 40 S M O K E          # 40 ms between keys: see scripts/gui/README.md, "Known traps"
# Before Ctrl+S: did the word reach the text area? (If not, the keys went elsewhere: say where focus is.)
gui_wait_until "the typed word is in the section's text area (focus is on [$(gui_focused | head -1)])" gui_text_contains entry 'Edit section text' "SMOKE"
gui_key ctrl+s
gui_wait_until "the file holds the edit" file_has "$RR/academic-paper.md" "SMOKE"
gui_check "only the typed word differs from the fixture" only_edit_is "$RR/academic-paper.md" "$FIX/academic-paper.md" "SMOKE"
gui_wait_until "the status says Saved" gui_tree_has "text='Saved'"
sleep 2
gui_check "nothing says Unsaved after the save (the dirty dot clears, RFC-069 §2.1)" bash -c '! python3 -I "$0/atspi_probe.py" omriss | grep -q "Unsaved"' "$GUI_DIR"
gui_shot C-saved
result C pass "saved; only the typed word differs from the fixture; Saved shown; no dirty marker left"

echo "== D: Esc, Ctrl+grave, Ctrl+F, then typing (a record, not a pass or fail)"
dnote() { printf '  D: %s\n' "$*"; }
heading() { gui_tree | grep -o "\[heading\] '[^']*'" | grep -v "DOCUMENT MAP" | head -1; }
h0=$(heading)
gui_key Escape; sleep 1
h1=$(heading); gui_shot D1-esc
dnote "Esc from the section editor (zoom out one level, keyboard-reference.md): the open section was ${h0:-none}; afterwards the heading is ${h1:-none}, the section text area is $(gui_tree_has 'Edit section text' && echo open || echo closed), focus is on [$(gui_focused | head -1)]; screenshot D1-esc.png"
gui_key ctrl+grave; sleep 1.5
if gui_tree_has "Plain File Text" || gui_tree_has "Plain file text"; then dnote "Ctrl+grave: the plain file text view opened"; else dnote "Ctrl+grave: the plain file text view did NOT open"; fi
gui_key ctrl+grave; sleep 1.5
if gui_tree_has "Edit the file text" || gui_tree_has "Show plain file text"; then dnote "second Ctrl+grave: back to the editor/outline (the view toggled)"; else dnote "second Ctrl+grave: nothing seen"; fi
gui_key ctrl+f; sleep 1.5
if gui_tree_has "[entry] 'Search"; then
  dnote "Ctrl+F: the search panel opened, and focus is on [$(gui_focused | head -1)]"
  quiet=$(gui_tree | grep -c -i "result" || true)
  gui_key --delay 40 i n v a r i a n t; sleep 1.5
  loud=$(gui_tree | grep -i "result" | head -2 | cut -c1-100 | tr '\n' ' ')
  if gui_tree | grep -qi "result"; then dnote "typing straight after Ctrl+F reached the search field (no click): the panel now shows: $loud"; else dnote "typing straight after Ctrl+F did NOT produce any search result text"; fi
else dnote "Ctrl+F: the search panel did NOT open"; fi
gui_key Escape; sleep 1
gui_shot D-after
result D rec "see the D lines above"

echo "== E: Ctrl+O again, structured-sample.json, in the same process"
open_via_dialog "$RR/structured-sample.json" "structured-sample.json"
gui_wait_until "a JSON document is open" gui_tree_has "scale"
dup=$(count_of "duplicate")
[ "$dup" -ge 2 ] && gui_log "ok: 'duplicate' appears $dup times (both keys are separate rows)" || gui_abort "the two duplicate keys are not both shown ($dup)"
gui_check "maintainer is present" gui_tree_has "maintainer"
gui_shot E-json-opened
result E pass "opened in the same process; both duplicate keys are separate rows"

echo "== F: change scale, Ctrl+S, Ctrl+Z, and the canaries"
gui_key Escape; sleep 1.5          # the overview: one card per member
gui_press button 'NUMBER scale'
gui_wait_until "scale is open" gui_tree_has "[entry] 'Number"
gui_focus_node entry 'Number'
gui_key --delay 40 ctrl+a 2 5 0 0
gui_key ctrl+s
gui_wait_until "the file holds 2500" file_has "$RR/structured-sample.json" "2500"
gui_check "one line differs from the fixture: scale" only_edit_is "$RR/structured-sample.json" "$FIX/structured-sample.json" "2500"
gui_check "the canary version still reads 1.50" file_has "$RR/structured-sample.json" "1.50"
gui_check "the canary offset still reads -0" file_has "$RR/structured-sample.json" "-0"
gui_shot F-saved
gui_key ctrl+z; sleep 2
if gui_text_contains entry 'Number' "1e3"; then fnote="Ctrl+Z: 1e3 is back in the field and scale is still the open value"; else fnote="Ctrl+Z: 1e3 is NOT back in the field"; fi
if gui_tree_has "Unsaved"; then fnote="$fnote; Unsaved changes is shown"; fi
echo "  F: $fnote"
gui_shot F-undone
result F pass "saved as 2500; one line differs; version 1.50 and offset -0 intact; $fnote"

echo "== G: close, reopen both files"
gui_quit
gui_launch "$RR/academic-paper.md"
gui_press button 'Abstract'
gui_wait_until "the Abstract is open" gui_tree_has "Edit section text"
gui_check "the saved word is in the section" gui_text_contains entry 'Edit section text' "SMOKE"
sm=$(python3 -I -c 'import sys; print(open(sys.argv[1], encoding="utf-8").read().count("SMOKE"))' "$RR/academic-paper.md")
[ "$sm" = 1 ] || gui_abort "SMOKE is in the file $sm times"
gui_shot G-reopened-md
gui_quit
gui_launch "$RR/structured-sample.json"
gui_wait_until "the JSON is open" gui_tree_has "scale"
gui_key Escape; sleep 1.5
gui_press button 'NUMBER scale'
gui_wait_until "scale is open" gui_tree_has "[entry] 'Number"
gui_check "the saved value is on screen after reopening: 2500" gui_text_contains entry 'Number' "2500"
scale_now=$(python3 -I -c 'import sys,re; print(re.search(r"\"scale\"\s*:\s*(\S+?),?\s*$", open(sys.argv[1], encoding="utf-8").read(), re.M).group(1))' "$RR/structured-sample.json")
gui_shot G-reopened-json
gui_quit
result G pass "both files reopen; the Markdown has the word once; scale on disk is $scale_now"

echo "== I: raw HTML in the preview"
for f in raw-html.md html_content.md; do
  gui_launch "$RR/$f"
  gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
  gui_press button 'Preview' 2>/dev/null || { gui_press button "$(gui_tree | grep -o "\[heading\] '[^']*'" | head -1 | sed "s/\[heading\] '//; s/'$//")"; }
  gui_wait_until "the preview is open" gui_tree_has "Preview"
  sleep 2
  t=$(title_of_window)
  case "$t" in *XSS*) gui_abort "the onerror payload ran: the window title is '$t'" ;; esac
  gui_log "window title after the preview of $f: '$t' (no XSS)"
  if [ "$f" = raw-html.md ]; then
    gui_check "the markup is visible text: <b>bold</b>" gui_tree_has "<b>bold</b>"
    gui_check "the table markup is visible text" gui_tree_has "<table>"
  else
    gui_check "the <em> of the fixture is visible text" gui_tree_has "<em>"
  fi
  gui_shot "I-preview-$f"
  gui_quit
done
result I pass "raw HTML shows as visible text, not rendered; the window title never became XSS"

echo "== H, the Linux variant (the checklist's H is Japanese Windows and is not run here)"
rm -rf "$OMRISS_GUI_WORK/xdg"; mkdir -p "$OMRISS_GUI_WORK"/xdg/config "$OMRISS_GUI_WORK"/xdg/state "$OMRISS_GUI_WORK"/xdg/cache "$OMRISS_GUI_WORK"/xdg/data
OMRISS_GUI_LANG=ja_JP.UTF-8 gui_launch
gui_check "the interface comes up in Japanese with no settings file" gui_tree_has "ツールバー"
gui_shot H-ja-launch
gui_quit
result H-ja pass "Linux variant only: ja_JP.UTF-8 with an empty config starts in Japanese. The checklist's H (Japanese Windows) is NOT run"

echo "== the tracked fixtures"
after=$(cd "$FIX" && sha256sum academic-paper.md structured-sample.json html_content.md)
[ "$baseline" = "$after" ] && echo "ok: the tracked fixtures are byte-identical to before the run" || gui_abort "a tracked fixture changed"
git -C "$GUI_REPO" diff --quiet -- crates/core/tests/fixtures && echo "ok: git sees no change under crates/core/tests/fixtures" || gui_abort "git sees a change in the fixtures"
echo "reduced-run: done"
