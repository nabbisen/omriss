#!/usr/bin/env bash
# RFC-080 section 15.1 item 3 (PR 2), Linux: in a window narrower than 44.25 rem the Document Map is a panel over the Writing Area's
# start edge, in the real application (WebKitGTK), with the real keyboard and pointer (xdotool on the private display). What is read
# is what a person gets: the accessibility tree (is the Map there, where the keyboard is), where the Writing Area's field is on the
# screen, and the bytes of the settings file.
#
#     bash scripts/gui/regress-map-panel.sh [opens|keys|closes|stays|saved]...        (all five by default)
#
#   opens   the window is made narrow: the Map goes (its strip stays); the strip, pressed with the pointer, opens it as a panel and
#           the keyboard is on a row of it; the Writing Area's field is where it was; Close (pointer) closes it and the keyboard
#           is on the strip.
#   keys    F9 opens the panel and the keyboard goes in it; F9 closes it and the keyboard returns to the Writing Area; Esc does the
#           same; "Go to the Document Map" opens it; F6 goes toolbar -> Document Map (the panel) -> Writing Area, round.
#   closes  opening a section (Enter on a row; a click on a row) closes the panel, on the Writing Area; a click outside closes it.
#   stays   a drop inside the panel moves the section and the panel stays; a release outside the tree cancels the drag and the
#           panel stays; Esc during a drag cancels the drag and the panel stays (the next Esc closes it).
#   saved   none of it is written to the settings file; when the window is widened again the saved choice (shown) applies: the Map
#           is a column, with no strip; narrow again, it is closed.
#
# Red on a build before PR 2: the first step fails (the Map is still a column in a window this narrow).
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(opens keys closes stays saved)
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this check needs the private session (its own display and accessibility bus)"
W="$OMRISS_GUI_WORK/map-panel"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
THREE=$'# One\n\nfirst\n\n# Two\n\nsecond\n\n# Three\n\nthird\n'

result() { printf 'RESULT %-7s %-72s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "map-panel-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
xd() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
# The window is made WIDTH wide; the page is told by the engine (a resize), and given a moment to lay out. 640 px is 40 rem at 100 %.
resize() { xd windowsize --sync "$GUI_X_WINDOW" "$1" 700; sleep 1.5; }
fresh() { # TEXT: a document, a settings file that says the Map is shown (the default) and English
  printf '%s' "$1" > "$doc"
  rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"
}
start() { gui_launch "$doc"; gui_wait_until "the page is there" gui_tree_has "[button] 'Save"; sleep 1; }
panel_open() { gui_tree_has "[landmark] 'Document Map'"; }
panel_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[landmark] 'Document Map'" <<<"$t"; }
strip_there() { gui_tree_has "[button] 'Show Document Map"; }
in_map() { gui_focused_within landmark 'Document Map'; }
in_writing() { gui_focused_is entry 'Edit section text'; }
in_toolbar() { gui_focused_within 'tool bar' 'Toolbar'; }
on_strip() { gui_focused_is button 'Show Document Map'; }
# Where a node is on the screen: X Y WIDTH HEIGHT.
box() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "$1" "$2" box; }
rows() { python3 -I "$GUI_DIR/atspi_rows.py" omriss 'combo box' 'Section actions'; }
# click ROLE NAME: the real pointer, at the middle of the node.
click() { local x y w h; read -r x y w h < <(box "$1" "$2") || return 1; [ -n "${x:-}" ] || return 1; xd mousemove $((x + w / 2)) $((y + h / 2)); sleep 0.2; xd click 1; sleep 0.8; }
# click_row N: the real pointer, on the label's part of row N (left of its actions button).
click_row() { local x y w h; read -r x y w h < <(rows | sed -n "${1}p"); [ -n "${x:-}" ] || return 1; xd mousemove $((x - 40)) $((y + h / 2)); sleep 0.2; xd click 1; sleep 0.8; }
shows() { gui_tree_has "[heading] '$1"; }
holds() { python3 -I -c 'import sys; sys.exit(0 if open(sys.argv[1], "rb").read() == sys.argv[2].encode() else 1)' "$doc" "$1"; }
field_x() { box entry 'Edit section text' | awk '{print $1 " " $3}'; }
open_with_f9() { gui_key F9; gui_wait_until "the panel is open" panel_open; }

for c in "${cases[@]}"; do
  fresh "$THREE"
  case "$c" in
    opens)
      start
      panel_open || fail "$c" "the Map is a column in the default window" "no Document Map"
      resize 640
      gui_wait_until "the Map has gone from the narrow window" panel_closed || fail "$c" "the Map is a column in a window of 640" "$(gui_tree | head -30 | tr '\n' ' ')"
      strip_there || fail "$c" "the strip is there" "no 'Show Document Map' button"
      result "$c" "in a window of 640 the Map is closed and its strip is there" pass
      before=$(field_x)
      click button 'Show Document Map' || fail "$c" "press the strip" "no strip to press"
      gui_wait_until "the panel is open" panel_open || fail "$c" "the strip opens the panel" "none"
      gui_wait_until "the keyboard is in the panel" in_map || fail "$c" "the keyboard goes into the panel" "$(gui_focused)"
      gui_log "the keyboard is on: $(gui_focused | head -1)"
      result "$c" "the strip opens the panel and the keyboard is on a row of it" pass
      after=$(field_x)
      [ "$before" = "$after" ] || fail "$c" "the Writing Area's field is where it was (x, width)" "was $before, is $after"
      result "$c" "the Writing Area's field did not move or shrink: $after" pass
      gui_tree_has "[button] 'Close the Document Map" || fail "$c" "the panel has its own Close" "$(gui_tree | grep -F '[button]' | head -20 | tr '\n' ' ')"
      gui_shot "map-panel-open"
      click button 'Close the Document Map' || fail "$c" "press Close" "no Close"
      gui_wait_until "the panel is closed" panel_closed || fail "$c" "Close closes the panel" "still open"
      gui_wait_until "the keyboard is on the strip" on_strip || fail "$c" "the keyboard returns to the strip it came from" "$(gui_focused)"
      result "$c" "Close closes the panel and the keyboard is on the strip" pass
      gui_quit
      ;;
    keys)
      start; resize 640
      gui_wait_until "the Map has gone" panel_closed
      gui_focus_node entry 'Edit section text'
      open_with_f9
      gui_wait_until "the keyboard is in the panel" in_map || fail "$c" "F9 puts the keyboard in the panel" "$(gui_focused)"
      result "$c" "F9 opens the panel and the keyboard is in it" pass
      gui_key F9; gui_wait_until "the panel is closed" panel_closed
      gui_wait_until "the keyboard is in the Writing Area" in_writing || fail "$c" "F9 returns the keyboard to the Writing Area" "$(gui_focused)"
      result "$c" "F9 closes it and the keyboard returns to the Writing Area" pass
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      gui_key Escape; gui_wait_until "the panel is closed" panel_closed
      gui_wait_until "the keyboard is in the Writing Area" in_writing || fail "$c" "Esc returns the keyboard to the Writing Area" "$(gui_focused)"
      result "$c" "Esc closes it and the keyboard returns to the Writing Area" pass
      gui_key ctrl+p; gui_wait_until "Quick Actions is open" gui_tree_has "[dialog] 'Quick Actions"
      gui_type_into entry 'Search actions' "go to the document map"
      gui_press button 'Go to the Document Map'
      gui_wait_until "the panel is open" panel_open || fail "$c" "Go to the Document Map opens it" "none"
      gui_wait_until "the keyboard is in the panel" in_map || fail "$c" "and the keyboard is in it" "$(gui_focused)"
      result "$c" "Go to the Document Map opens the panel and the keyboard is in it" pass
      gui_key F6; gui_wait_until "F6: the keyboard is in the Writing Area" in_writing || fail "$c" "F6 from the panel goes to the Writing Area" "$(gui_focused)"
      panel_open || fail "$c" "the panel stays while the keyboard leaves it (F6)" "it closed"
      gui_key F6; gui_wait_until "F6: the keyboard is in the toolbar" in_toolbar
      gui_key F6; gui_wait_until "F6: the keyboard is in the panel" in_map || fail "$c" "F6 from the toolbar goes to the open panel" "$(gui_focused)"
      result "$c" "F6 goes toolbar -> the panel -> the Writing Area, and leaving it closes nothing" pass
      gui_quit
      ;;
    closes)
      start; resize 640
      gui_wait_until "the Map has gone" panel_closed
      gui_focus_node entry 'Edit section text'
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      gui_key Down; sleep 0.4; gui_key Return
      gui_wait_until "the panel is closed" panel_closed || fail "$c" "Enter on a row opens the section and closes the panel" "still open"
      gui_wait_until "the keyboard is in the Writing Area" in_writing || fail "$c" "the keyboard is in the Writing Area" "$(gui_focused)"
      shows Two || fail "$c" "the section chosen is the one in the Writing Area" "$(gui_tree | grep -F '[heading]' | head -3 | tr '\n' ' ')"
      result "$c" "Enter on a row opens that section and closes the panel (keyboard in the Writing Area)" pass
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      click_row 3 || fail "$c" "click a row" "no row 3"
      gui_wait_until "the panel is closed" panel_closed || fail "$c" "a click on a row closes the panel" "still open"
      shows Three || fail "$c" "the row clicked is the section shown" "$(gui_tree | grep -F '[heading]' | head -3 | tr '\n' ' ')"
      result "$c" "a click on a row opens that section and closes the panel" pass
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      click entry 'Edit section text' || fail "$c" "click outside" "no field"
      gui_wait_until "the panel is closed" panel_closed || fail "$c" "a click outside closes the panel" "still open"
      result "$c" "a click outside the panel (in the Writing Area) closes it" pass
      gui_quit
      ;;
    stays)
      start; resize 640
      gui_wait_until "the Map has gone" panel_closed
      gui_focus_node entry 'Edit section text'
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      sleep 0.5
      # A press inside the panel that is not on a row (its title, the middle of its empty part) is not "outside": the panel stays.
      click heading 'Document Map' || fail "$c" "press the panel's title" "no title"
      sleep 0.5
      panel_open || fail "$c" "a press on the panel's title closes it" "it closed"
      read -r bx by bw bh < <(box button 'Show plain file text')
      xd mousemove $((bx + bw / 2)) $((by - 120)); sleep 0.2; xd click 1; sleep 0.8
      panel_open || fail "$c" "a press on the panel's empty part closes it" "it closed"
      result "$c" "a press inside the panel that is not on a row (its title, its empty part) leaves it open" pass
      # Esc during a drag cancels the drag, and the panel stays; the next Esc closes the panel. (This one is first: on today's build a drag
      # that was ended by a release outside the tree leaves the next drag without its Esc, in a window of any width: see the report.)
      read -r x1 y1 w1 h1 < <(rows | sed -n 1p); read -r x3 y3 w3 h3 < <(rows | sed -n 3p)
      px=$((x1 - 40)); py=$((y1 + h1 / 2))
      xd mousemove "$px" "$py"; sleep 0.2; xd mousedown 1; sleep 0.2
      tx=$((x3 - 40)); ty=$((y3 + h3 - 3))
      for i in 1 2 3 4 5 6; do xd mousemove $((px + (tx - px) * i / 6)) $((py + (ty - py) * i / 6)); sleep 0.05; done
      sleep 0.3
      gui_key Escape; sleep 0.6
      xd mouseup 1; sleep 0.8
      panel_open || fail "$c" "Esc during a drag does not close the panel" "it closed"
      gui_tree_has 'Move cancelled.' || fail "$c" "Esc during a drag cancels it" "no 'Move cancelled.' on the screen"
      gui_key Escape; gui_wait_until "the panel is closed by the next Esc" panel_closed || fail "$c" "the next Esc closes the panel" "still open"
      result "$c" "Esc during a drag cancels the drag and the panel stays; the next Esc closes it" pass
      gui_focus_node entry 'Edit section text'
      open_with_f9; gui_wait_until "the keyboard is in the panel" in_map
      sleep 0.5
      # A drop inside the panel: One is dragged below Three. (As regress-map-drop.sh: the pointer goes down on a row's label part, over the other in steps.)
      read -r x1 y1 w1 h1 < <(rows | sed -n 1p); read -r x3 y3 w3 h3 < <(rows | sed -n 3p)
      px=$((x1 - 40)); py=$((y1 + h1 / 2))
      xd mousemove "$px" "$py"; sleep 0.2; xd mousedown 1; sleep 0.2
      tx=$((x3 - 40)); ty=$((y3 + h3 - 3))
      for i in 1 2 3 4 5 6; do xd mousemove $((px + (tx - px) * i / 6)) $((py + (ty - py) * i / 6)); sleep 0.05; done
      sleep 0.3; xd mouseup 1; sleep 1
      panel_open || fail "$c" "the panel stays open after a drop" "it closed"
      gui_key ctrl+s; sleep 1.5
      holds $'# Two\n\nsecond\n\n# Three\n\nthird\n# One\n\nfirst\n\n' || fail "$c" "the drop moved the section" "$(cat "$doc" | head -c 200)"
      result "$c" "a drop inside the panel moves the section and the panel stays open" pass
      # A release outside the tree: the drag is cancelled, nothing moves, the panel stays.
      cp "$doc" "$W/after-drop.md"
      read -r x1 y1 w1 h1 < <(rows | sed -n 1p); read -r x3 y3 w3 h3 < <(rows | sed -n 3p)
      px=$((x1 - 40)); py=$((y1 + h1 / 2))
      xd mousemove "$px" "$py"; sleep 0.2; xd mousedown 1; sleep 0.2
      tx=$((x3 - 40)); ty=$((y3 + h3 - 3))
      for i in 1 2 3 4 5 6; do xd mousemove $((px + (tx - px) * i / 6)) $((py + (ty - py) * i / 6)); sleep 0.05; done
      eval "$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=')"
      for i in 1 2 3 4 5 6; do xd mousemove $((tx + (X + WIDTH - 20 - tx) * i / 6)) $((ty + (Y + HEIGHT / 2 - ty) * i / 6)); sleep 0.05; done
      sleep 0.3; xd mouseup 1; sleep 1
      panel_open || fail "$c" "the panel stays open after a release outside the tree" "it closed"
      gui_key ctrl+s; sleep 1.5
      cmp -s "$doc" "$W/after-drop.md" || fail "$c" "a release outside cancels the drag: nothing moved" "$(head -c 200 "$doc")"
      result "$c" "a release outside the tree cancels the drag and the panel stays open" pass
      gui_quit
      ;;
    saved)
      start; resize 640
      gui_wait_until "the Map has gone" panel_closed
      before=$(sha256sum "$SETTINGS" | cut -d' ' -f1)
      gui_focus_node entry 'Edit section text'
      open_with_f9; gui_key F9; gui_wait_until "the panel is closed" panel_closed
      click button 'Show Document Map' && gui_wait_until "the panel is open" panel_open
      click button 'Close the Document Map'; gui_wait_until "the panel is closed" panel_closed
      sleep 1.5
      [ "$(sha256sum "$SETTINGS" | cut -d' ' -f1)" = "$before" ] || fail "$c" "opening and closing the panel writes nothing" "the settings file changed: $(cat "$SETTINGS")"
      grep -q 'document_map_visible' "$SETTINGS" && fail "$c" "no Map choice is written" "$(cat "$SETTINGS")"
      result "$c" "opening and closing the panel (F9, strip, Close) writes nothing to the settings" pass
      resize 1062
      gui_wait_until "the Map is a column again" panel_open || true
      sleep 1
      panel_open || fail "$c" "widening the window gives the saved choice (the Map shown)" "no Document Map"
      strip_there && fail "$c" "no strip when the Map is a column" "the strip is there"
      result "$c" "when the window is widened the saved choice applies: the Map is a column, with no strip" pass
      # And narrow again: the panel starts closed, whatever it was before (the open state is never kept).
      resize 640
      gui_wait_until "the Map has gone from the narrow window again" panel_closed || fail "$c" "narrow again: the Map is closed" "$(gui_tree | head -30 | tr '\n' ' ')"
      strip_there || fail "$c" "narrow again: the strip is there" "no strip"
      result "$c" "narrow again, the Map is closed and its strip is there" pass
      gui_quit
      ;;
  esac
done
echo "regress-map-panel: done"
