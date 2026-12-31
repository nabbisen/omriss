#!/usr/bin/env bash
# RFC-080 section 15.11 (PR 3c) points 1 and 2: can an application raise an announcement on its own window, and does a real Orca speak it?
# A bare GTK 3 window (announce-probe.py) emits ATK's `notification` (polite and assertive), the old `announcement`, and `notification` on a label.
# Printed: the AT-SPI events that came (`object:announcement` with its politeness), and what Orca SPOKE (the file its speech-dispatcher wrote).
#
#     bash scripts/gui/measure-shell-announce.sh
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
. "$(dirname "${BASH_SOURCE[0]}")/silent-orca.sh"
silent_watch_start
gui_init
silent_speech_start
gui__private || gui_abort "this measurement needs the private session"
W="$OMRISS_GUI_WORK/shell-announce"; rm -rf "$W"; mkdir -p "$W"
trap 'kill ${PROBE:+"$PROBE"} ${LISTEN:+"$LISTEN"} 2>/dev/null; silent_orca_stop; silent_report; gui__cleanup' EXIT
silent_orca_start "$W/orca-debug.txt"
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY="$OMRISS_GUI_DISPLAY" python3 -W ignore "$GUI_DIR/announce-probe.py" 6000 4000 > "$W/probe.log" 2>&1 &
PROBE=$!
sleep 3
WID=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --name "Announce probe" | head -1)
DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$WID"
python3 -W ignore -I "$GUI_DIR/atspi_probe.py" announce-probe > "$W/tree-at-start.txt" 2>&1
ATSPI_EVENTS_APP=announce-probe python3 -W ignore -I "$GUI_DIR/atspi_events.py" 26 > "$W/events.txt" 2>&1 &
LISTEN=$!
wait "$LISTEN" 2>/dev/null
echo "probe said:"; cat "$W/probe.log"
echo "events:"; grep -c ' object:' "$W/events.txt"
grep 'announcement\|notification' "$W/events.txt" | cut -c1-220
echo "Orca spoke (spoken.log):"; cat "$OMRISS_SPOKEN_LOG"
echo "Orca debug, speech lines:"; grep "SPEECH OUTPUT" "$W/orca-debug.txt" | cut -c1-200
