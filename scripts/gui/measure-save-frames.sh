#!/usr/bin/env bash
# RFC-093 §3 point 5: does the window draw while a save holds the application's thread, and for how long does it not?
# A measurement, not a pass or fail: it prints the numbers a design of the save has to change.
#
#     bash scripts/gui/build-late-typing.sh --slow-save 2000 --ticker /tmp/omriss-frames
#     OMRISS_BIN=/tmp/omriss-frames/omriss bash scripts/gui/measure-save-frames.sh [HOLD_MS [RUNS]]
#
# The build repaints a 16 px square in the window's corner on every animation frame (`--ticker`) and stops every save
# HOLD_MS (the build's own) after its fsync (`--slow-save`), as a slow disk does. Three things are read from OUTSIDE the
# application, on the same clock, around one Ctrl+S that has something to write:
#   * the square's pixels, read from the X server (`xframes.py`): the frames the user could see;
#   * how late the application answers a cheap accessibility call (`atspi_pulse.py`): whether its thread is free;
#   * the moment the file holds the new text: when the write is over.
# Each run is first measured with no save at all (a control, so that a gap is the save's and not the machine's).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this measurement needs the private session (its own display and accessibility bus)"
runs=${2:-3}
mono() { python3 -I -c 'import time; print(time.monotonic_ns() // 10**6)'; }

file="$OMRISS_GUI_WORK/frames.md"
printf '# One\n\nalpha\n\n# Two\n\nbeta\n' > "$file"
gui_launch "$file" >/dev/null
gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
sleep 1
gui_focus_node entry 'Edit section text'; sleep 0.3
gui_key_retry 3 ctrl+End

summarise() { # NAME FILE KEY_MS — gaps of 100 ms or more, from the key press (ms), and the longest
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys
name, path, key = sys.argv[1], sys.argv[2], int(sys.argv[3])
t = [int(l.split()[0]) for l in open(path) if l.strip()]
gaps = [(a - key, b - a) for a, b in zip(t, t[1:])]
longest = max((g for _, g in gaps), default=0)
big = [(s, g) for s, g in gaps if g >= 100]
print(f"    {name}: {len(t)} events, longest gap {longest} ms; gaps of 100 ms or more (start after the key, length): {big}")
PY
}

one() { # LABEL SAVE(0|1) DIGIT — a digit typed first, so the file holds it when the write is over
  local label=$1 save=$2 digit=$3 W=$OMRISS_GUI_WORK
  gui_key --delay 40 "$digit"; sleep 1.0
  rm -f "$W"/frames.xf "$W"/frames.pulse
  DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xframes.py" "$GUI_X_WINDOW" 7 --out "$W/frames.xf" > "$W/frames.xf.out" 2>&1 &
  local xf=$!
  python3 -I "$GUI_DIR/atspi_pulse.py" omriss 7 --out "$W/frames.pulse" > "$W/frames.pulse.out" 2>&1 &
  local pu=$!
  sleep 2.5
  local key; key=$(mono)
  local done_at=""
  if [ "$save" = 1 ]; then
    gui__xkey "$GUI_X_WINDOW" ctrl+s
    # The write is over when the file holds the typed text.
    local limit=$((SECONDS + 8))
    until grep -q "$digit" "$file" 2>/dev/null; do
      [ "$SECONDS" -lt "$limit" ] || break
      sleep 0.005
    done
    done_at=$(mono)
  fi
  wait "$xf" "$pu"
  echo "  $label: key at $key${done_at:+, the file holds the text $((done_at - key)) ms later}"
  summarise "frames seen on the screen" "$W/frames.xf" "$key"
  summarise "accessibility answers   " "$W/frames.pulse" "$key"
}

echo "== control: typed, not saved"
one "control" 0 0
for i in $(seq 1 "$runs"); do
  echo "== save $i (a digit typed first: the file holds it when the write is over)"
  one "save $i" 1 "$i"
done
echo "== what the page itself was told (LATELOG frame gap lines; the page is asked for frames while the window is held)"
grep -h "frame gap" "$OMRISS_GUI_WORK"/omriss.log 2>/dev/null | head -20 || true
gui_quit
echo "measure-save-frames: done"
