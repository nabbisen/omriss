#!/usr/bin/env bash
# RFC-088 PR 2: what one keystroke and one Save cost in a large text area, and how long the
# read-back takes when an event is lost. For reading numbers, not for passing or failing.
#
#     bash scripts/gui/measure-large-input.sh SIZE_MB [raw|section]     (OMRISS_BIN names the build)
#
# Types one "x" and saves at once, and prints the seconds from the keystroke until the file
# holds it, and the peak resident memory of the application and its WebView processes.
# On a build in which events are lost, the time includes the read-back.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
mb=${1:?size in MB}; mode=${2:-raw}
export OMRISS_GUI_TIMEOUT=${OMRISS_GUI_TIMEOUT:-600}
gui_init
file="$OMRISS_GUI_WORK/measure-$mb.md"
python3 -I - "$mb" "$file" <<'PY'
import sys
mb, path = int(sys.argv[1]), sys.argv[2]
line = "lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.\n"
with open(path, "w", encoding="utf-8", newline="") as f:
    f.write("# Large input\n\n"); n = 0
    while n < mb * 1048576: f.write(line); n += len(line)
PY
x_count() { python3 -I -c 'import sys; print(open(sys.argv[1], encoding="utf-8").read().count("x"))' "$1"; }
rss_mb() { # resident MB of this run's processes: the app and its WebKit children
  ps -o rss= --ppid "$GUI_PID" -p "$GUI_PID" 2>/dev/null | awk '{s+=$1} END{printf "%d", s/1024}'
  # children of children (WebKitWebProcess is a child of the app)
}
gui_launch "$file"
case "$mode" in
  raw) gui_key ctrl+grave; gui_wait_until "the Edit button" gui_text button 'Edit'; gui_press button 'Edit'
       gui_wait_until "the editor" gui_tree_has "Edit the file text"; gui_focus_node entry 'Edit the file text' ;;
  section) gui_wait_until "the editor" gui_tree_has "Edit section text"; gui_focus_node entry 'Edit section text' ;;
esac
gui_log "before typing: $(rss_mb) MB resident (app and children)"
start=$(date +%s.%N)
gui_key x
gui_key ctrl+s
peak=0
until [ "$(x_count "$file")" = 1 ]; do
  r=$(rss_mb); [ "$r" -gt "$peak" ] && peak=$r
  now=$(date +%s.%N)
  python3 -c "import sys; sys.exit(0 if $now-$start < ${MEASURE_LIMIT:-600} else 1)" || { echo "  NOT SAVED within ${MEASURE_LIMIT:-600} s"; gui_quit; exit 1; }
  sleep 0.2
done
end=$(date +%s.%N)
python3 -c "print(f'  $mb MB $mode: keystroke + Ctrl+S until the file holds the x: {$end-$start:.1f} s; peak resident while waiting ~ $peak MB')"
gui_quit
