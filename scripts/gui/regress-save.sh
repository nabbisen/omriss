#!/usr/bin/env bash
# RFC-093 section 4.7, Linux: a save does not hold the window. A real pass or fail (`measure-save-frames.sh` is the
# measurement it came from).
#
#     bash scripts/gui/build-late-typing.sh --slow-save 2000 --ticker OUT_DIR
#     OMRISS_BIN=OUT_DIR/omriss bash scripts/gui/regress-save.sh
#
# Run it on a build whose every save stops 2000 ms after its fsync (a slow disk) and whose page repaints a square in the
# window's corner on every animation frame (`--ticker`). Three things are checked, read from OUTSIDE the application:
#   1. The window keeps drawing through the save: the longest gap between two changes of the square, from the pixels the X
#      server holds (`xframes.py`), is under 100 ms (the control, with no save, is about 26 ms), and the application keeps
#      answering a cheap accessibility call (`atspi_pulse.py`) within 100 ms.
#   2. A key typed during the hold reaches the section's field within a second (not 2 s later), and the file holds the text
#      that was saved and not the key typed after (RFC-093 4.2), until a second save.
#   3. Closing the window during the hold leaves the file whole (the text that was saved, never half of it) and no temporary
#      file beside it; the process ends after the write (RFC-093 4.5).
#   4. The settings file's writes are not on the window's thread either (RFC-093 4.6): hiding the Document Map writes
#      `settings.toml`, which the slowed build holds as it holds a save. The window keeps drawing and answering (as in 1), and
#      the file ends holding the choice.
#   5. A close during that write waits for it: the settings file is whole, holds the choice, and no temporary file is left.
#
# **Red on a build from before the code it checks** (`build-late-typing.sh --slow-save 2000 --ticker --ref REV OUT_DIR`):
# checks 1-3 on the commit before RFC-093 PR 1 (check 1 fails with a gap of about 2000 ms, as `measure-save-frames.sh`
# measured: 2021, 2035 and 2030 ms); checks 4 and 5 on the commit before RFC-093 PR 2.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this check needs the private session (its own display and accessibility bus)"
mono() { python3 -I -c 'import time; print(time.monotonic_ns() // 10**6)'; }
W=$OMRISS_GUI_WORK
file="$W/save.md"
conf="$W/xdg/config/omriss/settings.toml"   # the settings file of the application under test
# A temporary file of an earlier run (a build that did not wait for its write leaves one) is not this run's to find.
# OMRISS_SAVE_CHECKS="4 5" runs only those checks (a mutant that fails an earlier one still has to be seen failing the later).
want() { [ -z "${OMRISS_SAVE_CHECKS:-}" ] || [[ " $OMRISS_SAVE_CHECKS " == *" $1 "* ]]; }
fresh() { rm -f "$W"/.save.md.*; printf '# One\n\nalpha\n\n# Two\n\nbeta\n' > "$file"; }

# longest FILE — the longest gap between two stamps of FILE, in ms (the first column of each line)
longest() {
  python3 -I - "$1" <<'PY'
import sys
t = [int(l.split()[0]) for l in open(sys.argv[1]) if l.strip()]
print(max((b - a for a, b in zip(t, t[1:])), default=0))
PY
}

launch() {
  fresh
  gui_launch "$file" >/dev/null
  gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
  sleep 1
  gui_focus_node entry 'Edit section text'; sleep 0.3
  gui_key_retry 3 ctrl+End
}

if want 1; then
# ── 1. the window draws through a save ───────────────────────────────────────
echo "== 1. the window keeps drawing and answering through a save that holds 2 s"
launch
gui_key --delay 40 7; sleep 1.0
rm -f "$W"/save.xf "$W"/save.pulse
DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xframes.py" "$GUI_X_WINDOW" 7 --out "$W/save.xf" > "$W/save.xf.out" 2>&1 &
xf=$!
python3 -I "$GUI_DIR/atspi_pulse.py" omriss 7 --out "$W/save.pulse" > "$W/save.pulse.out" 2>&1 &
pu=$!
sleep 2.5
gui_key ctrl+s
written=""
limit=$((SECONDS + 15))
until grep -q 7 "$file" 2>/dev/null; do
  [ "$SECONDS" -lt "$limit" ] || break
  sleep 0.05
done
grep -q 7 "$file" && written=1
wait "$xf" "$pu"
frames=$(longest "$W/save.xf"); answers=$(longest "$W/save.pulse")
gui_log "longest gap: the square $frames ms, the accessibility answers $answers ms"
[ -n "$written" ] || gui_abort "the file never held the typed text"
grep -q "changed" "$W/save.xf" || gui_abort "the ticker was not seen: this is not a build from --ticker (xframes.py: $(tr '\n' ' ' <"$W/save.xf.out"))"
[ "$frames" -lt 100 ] || gui_abort "the window stopped drawing for $frames ms during a save (it must be under 100)"
[ "$answers" -lt 100 ] || gui_abort "the window stopped answering for $answers ms during a save (it must be under 100)"
gui_log "ok: through a save that holds 2 s the window drew with no gap over $frames ms and answered with none over $answers ms"
gui_quit

fi
if want 2; then
# ── 2. typing during the hold ────────────────────────────────────────────────
echo "== 2. a key typed during the hold reaches the field at once and stays unsaved until a second save"
launch
gui_key --delay 40 8; sleep 1.0
gui_key ctrl+s
sleep 0.6                                   # the write is held: it stops 2 s after its fsync
before=$(mono)
gui_key --delay 40 9
gui_wait_until "the key typed during the hold is in the field" gui_text_contains entry 'Edit section text' 9
took=$(( $(mono) - before ))
gui_log "the key typed during the hold was in the field after $took ms"
[ "$took" -lt 1000 ] || gui_abort "the key typed during the hold reached the field after $took ms (the hold is 2000)"
gui_wait_until "the first save is written" grep -q 8 "$file"
sleep 0.5
if grep -q 9 "$file"; then gui_abort "the file holds the key typed after the save began (RFC-093 4.2: that text was not written)"; fi
gui_log "ok: the file holds 8 and not the 9 typed during the write"
gui_key ctrl+s
gui_wait_until "the second save holds the rest" grep -q 9 "$file"
gui_log "ok: a second save wrote the 9"
gui_quit

fi
if want 3; then
# ── 3. a close during the hold ───────────────────────────────────────────────
echo "== 3. a close during the hold leaves the file whole and no temporary file"
launch
gui_key --delay 40 4 2; sleep 1.0
gui_key ctrl+s
sleep 0.6
closed=$(mono)
DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/x_delete_window.py" "$GUI_X_WINDOW"
pid=$GUI_PID
limit=$((SECONDS + 30))
while kill -0 "$pid" 2>/dev/null && [ "$SECONDS" -lt "$limit" ]; do sleep 0.05; done
kill -0 "$pid" 2>/dev/null && gui_abort "omriss did not end within 30 s of the close"
ended=$(( $(mono) - closed ))
gui_log "the process ended $ended ms after the close"
[ "$ended" -ge 800 ] || gui_abort "the process ended after $ended ms: it did not wait for the save (it stops 2000 ms after the fsync, 600 ms in)"
grep -q 42 "$file" || gui_abort "the file does not hold the text that was being saved: $(tr '\n' '|' <"$file")"
others=$(ls -A "$W" | grep -c '^\.save\.md\.' || true)
[ "$others" -eq 0 ] || gui_abort "a temporary file is left beside the file: $(ls -A "$W" | grep '^\.save\.md\.')"
gui_log "ok: the close waited for the save ($ended ms), the file holds the text, whole, and nothing else is beside it"
GUI_PID=""
fi
if want 4; then
# ── 4. a settings write does not hold the window ─────────────────────────────
echo "== 4. hiding the Document Map writes the settings file, held 2 s: the window keeps drawing and answering"
# No settings file: the Map is shown at the start (an earlier run, or check 4, may have left it hidden).
rm -f "$W"/conf.xf "$W"/conf.pulse "$conf"
launch
gui_key --delay 40 6; sleep 1.0
DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xframes.py" "$GUI_X_WINDOW" 7 --out "$W/conf.xf" > "$W/conf.xf.out" 2>&1 &
xf=$!
python3 -I "$GUI_DIR/atspi_pulse.py" omriss 7 --out "$W/conf.pulse" > "$W/conf.pulse.out" 2>&1 &
pu=$!
sleep 2.5
gui_press button 'Hide Document Map'
limit=$((SECONDS + 15))
until grep -q 'document_map_visible = false' "$conf" 2>/dev/null; do
  [ "$SECONDS" -lt "$limit" ] || break
  sleep 0.05
done
wait "$xf" "$pu"
frames=$(longest "$W/conf.xf"); answers=$(longest "$W/conf.pulse")
gui_log "longest gap while the settings file was written: the square $frames ms, the accessibility answers $answers ms"
grep -q 'document_map_visible = false' "$conf" 2>/dev/null || gui_abort "the settings file never held the choice: $(tr '\n' '|' <"$conf" 2>/dev/null)"
grep -q "changed" "$W/conf.xf" || gui_abort "the ticker was not seen: this is not a build from --ticker"
[ "$frames" -lt 100 ] || gui_abort "the window stopped drawing for $frames ms while the settings file was written (it must be under 100)"
[ "$answers" -lt 100 ] || gui_abort "the window stopped answering for $answers ms while the settings file was written (it must be under 100)"
gui_log "ok: while the settings file was written the window drew with no gap over $frames ms and answered with none over $answers ms"
gui_quit

fi
if want 5; then
# ── 5. a close during a settings write ───────────────────────────────────────
echo "== 5. a close during a settings write leaves the settings file whole and no temporary file"
rm -f "$conf"
launch
sleep 1
gui_press button 'Hide Document Map'
sleep 0.6                                   # the write is held: it stops 2 s after its fsync
closed=$(mono)
DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/x_delete_window.py" "$GUI_X_WINDOW"
pid=$GUI_PID
limit=$((SECONDS + 30))
while kill -0 "$pid" 2>/dev/null && [ "$SECONDS" -lt "$limit" ]; do sleep 0.05; done
kill -0 "$pid" 2>/dev/null && gui_abort "omriss did not end within 30 s of the close"
ended=$(( $(mono) - closed ))
gui_log "the process ended $ended ms after the close"
[ "$ended" -ge 800 ] || gui_abort "the process ended after $ended ms: it did not wait for the settings write (it stops 2000 ms after the fsync, 600 ms in)"
grep -q 'document_map_visible = false' "$conf" || gui_abort "the settings file does not hold the choice: $(tr '\n' '|' <"$conf" 2>/dev/null)"
python3 -I -c 'import sys, tomllib; tomllib.loads(open(sys.argv[1], encoding="utf-8").read())' "$conf" || gui_abort "the settings file is not whole TOML"
others=$(ls -A "$(dirname "$conf")" | grep -c '^\.settings\.toml\.' || true)
[ "$others" -eq 0 ] || gui_abort "a temporary file is left beside the settings file: $(ls -A "$(dirname "$conf")" | grep '^\.settings\.toml\.')"
gui_log "ok: the close waited for the settings write ($ended ms), the file holds the choice, whole, and nothing else is beside it"
GUI_PID=""
fi
echo "regress-save: done"
