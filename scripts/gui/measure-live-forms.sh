#!/usr/bin/env bash
# RFC-080 section 15.10 (PR 3b): which form of a live message WebKitGTK sends to AT-SPI as the event a screen reader speaks.
# Orca (live_region_presenter.py) presents a live message on `object:text-changed:insert` from a live region, and on `object:announcement`;
# it ignores children-changed. This makes each candidate form arrive in a bare WebKitGTK window (live-forms-probe.py) and prints the events
# that came with it.
#
#     bash scripts/gui/measure-live-forms.sh
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this measurement needs the private session"
W="$OMRISS_GUI_WORK/live-forms"; rm -rf "$W"; mkdir -p "$W"
trap 'kill "${PROBE:-0}" "${LISTEN:-0}" 2>/dev/null; gui__cleanup' EXIT
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY="$OMRISS_GUI_DISPLAY" python3 -W ignore "$GUI_DIR/live-forms-probe.py" 50 6000 ${FEATURE:-} > "$W/probe.log" 2>&1 &
PROBE=$!
sleep 3
# A browser's accessible tree is made only once a client asks for it: ask, as a screen reader does as it starts.
python3 -W ignore -I "$GUI_DIR/atspi_probe.py" live-forms-probe > "$W/tree-at-start.txt" 2>&1
ATSPI_EVENTS_APP=live-forms-probe python3 -W ignore -I "$GUI_DIR/atspi_events.py" 40 > "$W/events.txt" 2>&1 &
LISTEN=$!
wait "$LISTEN" 2>/dev/null
python3 -W ignore -I "$GUI_DIR/atspi_probe.py" live-forms-probe > "$W/tree-at-end.txt" 2>&1
echo "events: $(grep -c ' object:' "$W/events.txt")"
grep 'FORM-\|announcement' "$W/events.txt" | cut -c1-250
