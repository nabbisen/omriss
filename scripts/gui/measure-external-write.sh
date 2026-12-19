#!/usr/bin/env bash
# RFC-090 §8.2.6: what it costs when omriss writes a large text into a field, from the key on,
# with real keys. For reading numbers, not for passing or failing.
#
#     bash scripts/gui/measure-external-write.sh SIZE_MB [REPS]     (OMRISS_BIN names the build)
#
# A Markdown file with a section "Big" of SIZE_MB and a small section. Measured, REPS times each
# (default 5): `open` (Enter on Big's card in the overview), `back` and `forward` (Alt+Left to
# Big and Alt+Right away from it: the field on screen is given another text), `undo` and `redo`
# (Ctrl+Z and Ctrl+Y of a saved one-letter edit in Big). Prints one line for each measurement;
# `action_cost.py` says what its three numbers are. Each takes 13 s.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
mb=${1:?size in MB}; reps=${2:-5}
export OMRISS_GUI_TIMEOUT=${OMRISS_GUI_TIMEOUT:-600}
gui_init
file="$OMRISS_GUI_WORK/external-$mb.md"
python3 -I - "$mb" "$file" <<'PY'
import sys
mb, path = float(sys.argv[1]), sys.argv[2]
line = "lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.\n"
with open(path, "w", encoding="utf-8", newline="") as f:
    f.write("# Big\n\n"); n = 0
    while n < mb * 1048576: f.write(line); n += len(line)
    f.write("\n# Small\n\nshort\n")
PY
gui_launch "$file"
gui_require_input
measure() { # LABEL=KEY…
  gui_focus_window
  python3 -I "$GUI_DIR/action_cost.py" "$GUI_PID" "$GUI_X_WINDOW" "$OMRISS_GUI_DISPLAY" "$@" | sed "s/^/  $mb MB /"
}
settle() { sleep 3; }

# open: the overview's selected card is Big. The file opens in Big's editor; an Escape sent
# before that large text area has the caret is lost, so wait for it.
gui_wait_until "Big's editor" gui_tree_has "[entry] 'Edit section text'"; settle
gui_key Escape; gui_wait_until "the overview" gui_tree_has "[button] 'H1 Small'"; settle
for _ in $(seq "$reps"); do
  measure open=Return; settle
  gui_key Escape; gui_wait_until "the overview" gui_tree_has "[button] 'H1 Small'"; settle
done

# back and forward: Big, then Small in the same field. Small is opened from the Document Map by its keys
# (Shift+F6 goes to the map, at Big's row; Down and Enter open the next row): its rows are not buttons to the
# accessibility tree, a click at a position moves with every change of the map's layout, and Search is no way
# here: at 1 MB typing into it lists every hit.
gui_press button 'H1 Big'; gui_wait_until "Big" gui_tree_has "[heading] 'Big"; settle
in_the_map() { python3 -W ignore -I "$GUI_DIR/atspi_focused.py" omriss --ancestors 2>/dev/null | grep -q "< \[landmark\] 'Document Map'"; }
for _ in 1 2 3 4; do in_the_map && break; gui_key shift+F6; sleep 1.5; done
gui_check "the keyboard is in the Document Map" in_the_map
gui_key Down; sleep 0.5; gui_key Return
gui_wait_until "Small" gui_tree_has "[heading] 'Small"; settle
sleep 1; gui_focus_node entry 'Edit section text'
specs=()
for _ in $(seq "$reps"); do specs+=(back=alt+Left forward=alt+Right); done
measure "${specs[@]}"
gui_check "forward left Small on screen" gui_tree_has "[heading] 'Small"

# undo and redo of a saved one-letter edit in Big.
gui_key alt+Left; gui_wait_until "Big" gui_tree_has "[heading] 'Big"; settle
gui_focus_node entry 'Edit section text'; gui_key ctrl+Home; gui_key x; settle
before=$(stat -c %y "$file"); gui_key ctrl+s
saved() { [ "$(stat -c %y "$file")" != "$before" ]; }
gui_wait_until "saved" saved; settle
specs=()
for _ in $(seq "$reps"); do specs+=(undo=ctrl+z redo=ctrl+y); done
measure "${specs[@]}"
gui_quit
