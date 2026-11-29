#!/usr/bin/env bash
# RFC-068 §14: what one keystroke costs in a text area of SIZE_MB, from input to idle, with real
# keystrokes. For reading numbers (the editing limit's sweep), not for passing or failing.
#
#     bash scripts/gui/measure-keystroke.sh SIZE_MB [raw|section] [KEYS]     (OMRISS_BIN names the build)
#
# Opens a one-section Markdown file of about SIZE_MB, opens the plain file text editor (or the
# section's text area), and runs `keystroke_cost.py`: KEYS keystrokes (default 5), each timed to the
# last busy 20 ms window of the application and its WebKit processes.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
mb=${1:?size in MB (decimals allowed)}; mode=${2:-raw}; keys=${3:-5}
export OMRISS_GUI_TIMEOUT=${OMRISS_GUI_TIMEOUT:-600}
gui_init
file="$OMRISS_GUI_WORK/keystroke-$mb.md"
python3 -I - "$mb" "$file" <<'PY'
import sys
mb, path = float(sys.argv[1]), sys.argv[2]
line = "lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.\n"
with open(path, "w", encoding="utf-8", newline="") as f:
    f.write("# Large input\n\n"); n = 0
    while n < mb * 1048576: f.write(line); n += len(line)
PY
gui_launch "$file"
case "$mode" in
  raw) gui_key ctrl+grave; gui_wait_until "the Edit button" gui_text button 'Edit'; gui_press button 'Edit'
       gui_wait_until "the editor" gui_tree_has "Edit the file text"; gui_focus_node entry 'Edit the file text' ;;
  section) gui_wait_until "the editor" gui_tree_has "Edit section text"; gui_focus_node entry 'Edit section text' ;;
esac
sleep 3
gui_require_input
gui_focus_window
echo "== $mb MB ($(stat -c %s "$file") bytes), $mode"
python3 -I "$GUI_DIR/keystroke_cost.py" "$GUI_PID" "$GUI_X_WINDOW" "$OMRISS_GUI_DISPLAY" "$keys"
gui_quit
