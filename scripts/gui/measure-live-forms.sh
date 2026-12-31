#!/usr/bin/env bash
# RFC-080 section 15.10 (PR 3b): which form of a live message WebKitGTK sends to AT-SPI as the event a screen reader speaks.
# Orca (live_region_presenter.py) presents a live message on `object:text-changed:insert` from a live region, and on `object:announcement`;
# it ignores children-changed. This makes each candidate form arrive in a bare WebKitGTK window (live-forms-probe.py) and prints the events
# that came with it. With ORCA=1 a real Orca runs with its speech in a FILE and no sound (silent-orca.sh), its window the focused one (it
# ignores an application that is not the active one), and what it SPOKE is printed: the end of the line, not a reading of its source.
#
#     bash scripts/gui/measure-live-forms.sh                 events only
#     ORCA=1 bash scripts/gui/measure-live-forms.sh          events and Orca's speech
#     FEATURE=IsAriaLiveRegionManagement bash ...            with that WebKit feature switched on (internal; makes no difference in 2.54.6)
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
. "$(dirname "${BASH_SOURCE[0]}")/silent-orca.sh"
[ "${ORCA:-0}" = 1 ] && silent_watch_start
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this measurement needs the private session"
W="$OMRISS_GUI_WORK/live-forms"; rm -rf "$W"; mkdir -p "$W"
trap 'kill ${PROBE:+"$PROBE"} ${LISTEN:+"$LISTEN"} 2>/dev/null; [ "${ORCA:-0}" = 1 ] && { silent_orca_stop; silent_report; }; gui__cleanup' EXIT
if [ "${ORCA:-0}" = 1 ]; then silent_speech_start; silent_orca_start "$W/orca-debug.txt"; fi
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY="$OMRISS_GUI_DISPLAY" python3 -W ignore "$GUI_DIR/live-forms-probe.py" 50 6000 ${FEATURE:-} > "$W/probe.log" 2>&1 &
PROBE=$!
sleep 3
if [ "${ORCA:-0}" = 1 ]; then
  WID=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --name "Live forms" | head -1)
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$WID"
fi
# A browser's accessible tree is made only once a client asks for it: ask, as a screen reader does as it starts.
python3 -W ignore -I "$GUI_DIR/atspi_probe.py" live-forms-probe > "$W/tree-at-start.txt" 2>&1
ATSPI_EVENTS_APP=live-forms-probe python3 -W ignore -I "$GUI_DIR/atspi_events.py" 40 > "$W/events.txt" 2>&1 &
LISTEN=$!
wait "$LISTEN" 2>/dev/null
python3 -W ignore -I "$GUI_DIR/atspi_probe.py" live-forms-probe > "$W/tree-at-end.txt" 2>&1
echo "forms that reached the page: $(grep -o 'FORM-[a-z0-9-]*' "$W/tree-at-end.txt" | sort -u | wc -l) (steps that put words in the page)"
echo "events: $(grep -c ' object:' "$W/events.txt")"
echo "text-changed or announcement events from the page: $(grep -c 'object:text-changed\|object:announcement' "$W/events.txt")"
grep ' object:children-changed:add ' "$W/events.txt" | grep ' live=' | cut -c1-200
if [ "${ORCA:-0}" = 1 ]; then
  echo "Orca spoke (the stack's spoken.log):"
  cat "$OMRISS_SPOKEN_LOG"
fi
