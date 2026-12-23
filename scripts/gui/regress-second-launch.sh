#!/usr/bin/env bash
# RFC-074 §21.2.3: a second launch of omriss does not touch the first. While omriss runs with a document, with typing in it that
# is not yet saved, another omriss is started with another file: both processes and both windows stay, the first window's
# accessible tree is intact, and its unsaved typing is still there (a save writes it).
#
#     bash scripts/gui/regress-second-launch.sh
#
# Why: the application's ID (`crates/app/src/identity.rs`) must not make the application unique. With tao's `with_app_id`
# (a GApplication registered under the ID) the second launch is handed to the first instance, which panics ("Virtualdom should
# be set before initialization") and loses the document. **Run on a build with `with_app_id`, it must fail** (OMRISS_BIN).
#
# Prints a RESULT line per step; a step that fails ends the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gui_init
W="$OMRISS_GUI_WORK/second-launch"
rm -rf "$W"; mkdir -p "$W"
printf '# First\n\nalpha\n' > "$W/first.md"
printf '# Second\n\nbeta\n' > "$W/second.md"
SECOND_PID=""

result() { printf 'RESULT %-8s %-66s %s\n' "$1" "$2" "$3"; }
second_stop() { [ -z "$SECOND_PID" ] || { kill "$SECOND_PID" 2>/dev/null || true; SECOND_PID=""; }; }
fail() {
  result "$1" "$2" "FAIL: $3"
  echo "--- the first instance's output:"; tail -n 8 "$OMRISS_GUI_WORK/omriss.log" 2>/dev/null
  echo "--- the second's:"; tail -n 8 "$OMRISS_GUI_WORK/omriss-second.log" 2>/dev/null
  # A window that has gone cannot be photographed.
  ! alive "${FIRST_PID:-0}" || gui_shot "second-launch-FAIL-$1"
  second_stop; exit 1
}
trap 'second_stop; gui__cleanup' EXIT
# The tree of one process (two instances have one name on the registry).
tree_of() { python3 -I "$GUI_DIR/atspi_probe.py" omriss "--pid=$1"; }
alive() { kill -0 "$1" 2>/dev/null; }

# ── the first instance, with typing that is not saved ────────────────────────
gui_launch "$W/first.md"
gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
FIRST_PID=$GUI_PID; FIRST_WINDOW=$GUI_X_WINDOW
sleep 1
gui_focus_node entry 'Edit section text'; sleep 0.3
gui_key --delay 40 Z; sleep 0.8
gui_wait_until "the typing is in the field" gui_text_contains entry 'Edit section text' 'Z'
before=$(tree_of "$FIRST_PID") || fail first "the first instance's tree is read" "no tree"
grep -qF "[landmark] 'Document Map'" <<<"$before" || fail first "the first instance's tree has the Document Map" "$before"
result first "one instance (pid $FIRST_PID) with a document and a Z not yet saved" "pass"

# ── the second launch ────────────────────────────────────────────────────────
gui__spawn "$W/second.md" "$OMRISS_GUI_WORK/omriss-second.log"
# What it is: the newest omriss process of this session that is not the first. Gone at once = it handed its file over and left.
deadline=$((SECONDS + OMRISS_GUI_TIMEOUT))
while :; do
  for p in $(gui__pids); do [ "$p" = "$FIRST_PID" ] || SECOND_PID=$p; done
  [ -z "$SECOND_PID" ] || break
  alive "$FIRST_PID" || fail second "the first instance is still running" "pid $FIRST_PID has gone (a panic of the first instance loses its document)"
  [ "$SECONDS" -lt "$deadline" ] || fail second "a second process starts and stays" "no second process: it left, handing its file to the first instance?"
  sleep 0.2
done
two_windows() { local ids; ids=$(gui__omriss_windows); [ "$(wc -w <<<"$ids")" -ge 2 ]; }
deadline=$((SECONDS + OMRISS_GUI_TIMEOUT))
until two_windows; do
  alive "$FIRST_PID" || fail second "the first instance is still running" "pid $FIRST_PID has gone (a panic of the first instance loses its document)"
  [ "$SECONDS" -lt "$deadline" ] || fail second "the second instance has a window of its own" "windows: '$(gui__omriss_windows)'"
  sleep 0.2
done
sleep 2   # a first instance that is going to fail after the second's request does so within this
alive "$FIRST_PID" || fail second "the first instance is still running" "pid $FIRST_PID has gone (a panic of the first instance loses its document)"
alive "$SECOND_PID" || fail second "the second instance is still running" "pid $SECOND_PID has gone"
windows=$(gui__omriss_windows)
grep -qw "$FIRST_WINDOW" <<<"$windows" || fail second "the first window is still there" "windows: $windows, the first was $FIRST_WINDOW"
result second "two processes ($FIRST_PID, $SECOND_PID) and two windows ($windows)" "pass"
grep -q 'panicked' "$OMRISS_GUI_WORK/omriss.log" && fail first "the first instance did not panic" "$(grep -m1 panicked "$OMRISS_GUI_WORK/omriss.log")"

# ── what each shows ──────────────────────────────────────────────────────────
second_tree=$(tree_of "$SECOND_PID") || fail second "the second instance's tree is read" "no tree"
grep -qF "[landmark] 'Document Map'" <<<"$second_tree" && grep -qF "Second" <<<"$second_tree" \
  || fail second "the second instance shows its own file" "$(head -30 <<<"$second_tree")"
after=$(tree_of "$FIRST_PID") || fail first "the first instance's tree is still read" "no tree"
[ "$(wc -l <<<"$after")" = "$(wc -l <<<"$before")" ] || fail first "the first instance's tree is intact" "$(wc -l <<<"$before") lines before, $(wc -l <<<"$after") after"
grep -qF "First" <<<"$after" && ! grep -qF "Second" <<<"$after" || fail first "the first instance still shows its own file" "$(head -30 <<<"$after")"
result first "the first window's tree is intact ($(wc -l <<<"$after") lines) and shows its file" "pass"
result second "the second window shows its own file" "pass"

# ── the unsaved typing ───────────────────────────────────────────────────────
GUI_X_WINDOW=$FIRST_WINDOW; GUI_PID=$FIRST_PID
gui_focus_window; sleep 0.5
gui_key ctrl+s; sleep 0.3
gui_wait_until "the first file holds the typing" grep -q 'Z' "$W/first.md"
grep -q '^# First' "$W/first.md" || fail first "the file keeps its heading" "$(cat "$W/first.md")"
grep -q '^# Second' "$W/second.md" && [ "$(wc -l < "$W/second.md")" = 3 ] || fail second "the second file is untouched" "$(cat "$W/second.md")"
result first "a save in the first window writes the typing: it was not lost" "pass"

second_stop
result all "second launch" "ok"
