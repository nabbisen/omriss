#!/usr/bin/env bash
# RFC-092 sections 5-8, Linux: a section is moved by dragging its row in the Document Map, with the real pointer (xdotool
# presses, moves and releases the button on the private display). What is read is what a person gets: the bytes of the file
# after a save, the Writing Area's heading, and the words in the status line.
#
#     bash scripts/gui/regress-map-drop.sh
#
# **Red on a build that discards the drop** (the Map before RFC-092 PR 2: `build-late-typing.sh --ref REV OUT_DIR` with REV the
# commit before it): the first case fails, because nothing moves.
#
#   1. Drag One below Three: the file is the three sections in the order Two, Three, One, saved as the document was
#      moved, and the Writing Area is on One (section 6: the session follows the drop).
#   2. A press and a release on one row, with the pointer moved over another between them, is a click: the section opens
#      and nothing moves (section 5, D1).
#   3. Drag a section onto its own child: refused, with the reason in the status line; the file is as it was (section 5).
#   4. Esc during a drag cancels it: nothing moves, and the status line says so (D3).
#   5. Let go outside the Map: nothing moves, and the status line says so (D2).
#   6. A long Map scrolls while the pointer is held near its bottom edge, and does not move anything (D4).
#   7. After a release outside the Map, after a drop and after an Esc, the next drag's Esc cancels it (section 12.4).
#   8. After a drag of a Map row, text of the Writing Area is selected with the mouse, and the selection is read from the
#      accessibility tree: a line of the field, and the section's heading (page text: where the page's `selectstart` rule acts,
#      which a drag in a text field does not reach). RFC-092 section 12.4.1: the fix of 12.4 must not forbid every selection;
#      red under the mutation "every press forbids selection" (it passes the field's line and fails the heading).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this check needs the private session (its own display and accessibility bus)"

W="$OMRISS_GUI_WORK/map-drop"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
holds() { python3 -I -c 'import sys; sys.exit(0 if open(sys.argv[1], "rb").read() == sys.argv[2].encode() else 1)' "$doc" "$1"; }
xd() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
rows() { python3 -I "$GUI_DIR/atspi_rows.py" omriss 'combo box' 'Section actions'; }
shows() { gui_tree_has "[heading] '$1"; }
says() { gui_tree_has "$1"; }

# row_box N: "X Y W H" of the Nth row's actions button, which is as tall as its row.
row_box() { rows | sed -n "${1}p"; }
# point N ZONE: where the pointer goes to be in that zone of row N: left of the button, in the label's part of the row.
point() {
  local n=$1 zone=$2 x y w h
  read -r x y w h < <(row_box "$n") || gui_abort "no row $n"
  [ -n "${x:-}" ] || gui_abort "no row $n in the accessibility tree"
  x=$((x - 40))
  case $zone in
    before) y=$((y + 3)) ;;
    after)  y=$((y + h - 3)) ;;
    *)      y=$((y + h / 2)) ;;
  esac
  echo "$x $y"
}
# press N: the button goes down on row N. over N ZONE: the pointer goes there in steps, so that every zone on the way is entered.
press() { local x y; read -r x y < <(point "$1" into); xd mousemove "$x" "$y"; sleep 0.2; xd mousedown 1; sleep 0.2; PX=$x; PY=$y; }
over() {
  local x y i; read -r x y < <(point "$1" "$2")
  for i in 1 2 3 4 5 6; do xd mousemove $((PX + (x - PX) * i / 6)) $((PY + (y - PY) * i / 6)); sleep 0.05; done
  PX=$x; PY=$y; sleep 0.3
}
let_go() { xd mouseup 1; sleep 0.8; }
save() { gui_key ctrl+s; sleep 1.5; }

launch() { # TEXT
  printf '%s' "$1" > "$doc"
  gui_launch "$doc" >/dev/null
  gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
  sleep 1
  gui_wait_until "the rows are there" bash -c "[ \"\$(python3 -I '$GUI_DIR/atspi_rows.py' omriss 'combo box' 'Section actions' | wc -l)\" -ge 2 ]"
}

THREE=$'# One\n\nfirst\n\n# Two\n\nsecond\n\n# Three\n\nthird\n'

# 1. A drop moves the section, and the session follows it.
launch "$THREE"
press 1; over 3 after; let_go
gui_check "the Writing Area is on the moved section" shows One
gui_check "the status line says what was moved" says 'Moved “One” after “Three”.'
save
gui_check "One is after Three, in the file" holds $'# Two\n\nsecond\n\n# Three\n\nthird\n# One\n\nfirst\n\n'
printf 'RESULT %-34s %s\n' drop-after pass
gui_quit

# 2. A click is a click, even with the pointer moved over another row and back.
launch "$THREE"
press 2; over 3 before; over 2 into; let_go
gui_check "the row was opened" shows Two
save
gui_check "nothing was moved" holds "$THREE"
printf 'RESULT %-34s %s\n' click-after-moving pass
gui_quit

# 3. A section cannot be dropped into its own child, and says why.
NESTED=$'# A\n\nalpha\n\n## B\n\nbeta\n\n# C\n\ngamma\n'
launch "$NESTED"
press 1; over 2 into; let_go
gui_check "the reason is in the status line" says 'Cannot move a section into its own descendant.'
save
gui_check "nothing was moved" holds "$NESTED"
printf 'RESULT %-34s %s\n' refused-into-own-child pass
gui_quit

# 4. Esc cancels a drag, wherever the pointer is.
launch "$THREE"
press 1; over 3 after
gui_key Escape; sleep 0.5
let_go
gui_check "the status line says the move was cancelled" says 'Move cancelled.'
save
gui_check "nothing was moved" holds "$THREE"
printf 'RESULT %-34s %s\n' esc-cancels pass
gui_quit

# 5. A release outside the Map cancels it.
launch "$THREE"
press 1; over 3 after
eval "$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=')"
PX0=$PX; PY0=$PY
for i in 1 2 3 4 5 6; do xd mousemove $((PX0 + (X + WIDTH * 3 / 4 - PX0) * i / 6)) $((PY0 + (Y + HEIGHT / 2 - PY0) * i / 6)); sleep 0.05; done
sleep 0.3
let_go
gui_check "the status line says the move was cancelled" says 'Move cancelled.'
save
gui_check "nothing was moved" holds "$THREE"
printf 'RESULT %-34s %s\n' release-outside-cancels pass
gui_quit

# 6. A long Map scrolls while the pointer is held near its bottom edge.
LONG=""
for n in $(seq 1 60); do printf -v part '# Section %02d\n\ntext %02d\n\n' "$n" "$n"; LONG+=$part; done
launch "$LONG"
read -r x1 y1 w1 h1 < <(row_box 1)
press 1
# The tree's bottom edge: the last row that is on the screen; the pointer goes just above the window's bottom edge of the Map.
eval "$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=')"
map_bottom=$(python3 -I "$GUI_DIR/atspi_rows.py" omriss 'button' 'Show plain file text' | awk 'NR==1 {print $2}')
[ -n "$map_bottom" ] || gui_abort "no Show plain file text button to find the Map's bottom by"
for i in 1 2 3 4 5 6; do xd mousemove "$PX" $((PY + (map_bottom - 8 - PY) * i / 6)); sleep 0.05; done
sleep 2
read -r x2 y2 w2 h2 < <(row_box 1)
# Let go outside the Map, so that nothing is dropped on whichever row the pointer is over.
xd mousemove $((X + WIDTH * 3 / 4)) $((Y + HEIGHT / 2)); sleep 0.3
let_go
gui_log "the first row was at y=$y1, and at y=$y2 after 2 s held near the bottom edge"
gui_check "the Map scrolled while the pointer was near its bottom edge" test "$y2" -lt "$((y1 - 100))"
save
gui_check "nothing was moved" holds "$LONG"
printf 'RESULT %-34s %s\n' autoscroll pass
gui_quit
# 7. No ending of a drag leaves the next one unable to cancel (RFC-092 section 12.4): a drag is let go outside the Map, which
# is a cancel, and the page had selected text of the Writing Area on its way, so that the next Esc was swallowed and the
# release dropped the section. Each ending, then a drag that Esc cancels: the file must be what the ending left.
unchanged_after_a_cancelled_drag() { # NAME: the file as it is is kept; a drag of row 1 to below row 3, Esc, the release
  local before="$W/before.md"
  save; cp "$doc" "$before"
  press 1; over 3 after
  gui_key Escape; sleep 0.5
  let_go
  gui_check "$1: the status line says the move was cancelled" says 'Move cancelled.'
  save
  gui_check "$1: a drag cancelled with Esc moved nothing" cmp -s "$doc" "$before"
}
launch "$THREE"
# the ending: a release outside the Map
press 1; over 3 after
eval "$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=')"
PX0=$PX; PY0=$PY
for i in 1 2 3 4 5 6; do xd mousemove $((PX0 + (X + WIDTH * 3 / 4 - PX0) * i / 6)) $((PY0 + (Y + HEIGHT / 2 - PY0) * i / 6)); sleep 0.05; done
sleep 0.3
let_go
printf 'RESULT %-34s %s\n' ending-outside-release pass
unchanged_after_a_cancelled_drag "after a release outside"
printf 'RESULT %-34s %s\n' esc-cancels-after-outside-release pass
# the ending: a drop (the order is now Two, Three, One)
press 1; over 3 after; let_go
unchanged_after_a_cancelled_drag "after a drop"
printf 'RESULT %-34s %s\n' esc-cancels-after-a-drop pass
# the ending: a drag cancelled with Esc
press 1; over 3 after; gui_key Escape; sleep 0.5; let_go
unchanged_after_a_cancelled_drag "after an Esc"
printf 'RESULT %-34s %s\n' esc-cancels-after-an-esc pass
gui_quit

# 8. Selecting text with the mouse is basic editing, and the page does not take it (RFC-092 section 12.4.1). The fix of 12.4 forbids a
# selection only while the press that started it was in the Map. After a drag from the Map (a drop, and then a release outside it), a
# drag along the section's heading selects the heading's words, and a drag along a line of the field selects the line; what is
# selected is what the tree says. (A drag in a text field does not reach the page's `selectstart` rule: the heading is page text, the
# case the rule is about, and the one a mutation "every press forbids selection" is seen on.)
selection_of() { python3 -I "$GUI_DIR/atspi_selection.py" omriss "$1" "$2"; }
drag_along() { # ROLE NAME YOFFSET: the pointer goes down at the node's start, along its width, and up
  local x y w h i
  read -r x y w h < <(python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "$1" "$2" box) || gui_abort "no $1 '$2'"
  local y1=$((y + $3))
  xd mousemove $((x + 3)) "$y1"; sleep 0.3; xd mousedown 1; sleep 0.2
  for i in 1 2 3 4 5 6; do xd mousemove $((x + 3 + (w - 60) * i / 6)) "$y1"; sleep 0.05; done
  sleep 0.2; xd mouseup 1; sleep 0.6
}
selects() { # ROLE NAME YOFFSET WANT: after a drag along the node, the tree says WANT is selected in it
  drag_along "$1" "$2" "$3"
  gui_log "selected in $1 '$2': $(selection_of "$1" "$2")"
  [ "$(selection_of "$1" "$2")" = "$4" ]
}
outside_release() {
  press 1; over 3 after
  eval "$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=')"
  PX0=$PX; PY0=$PY
  for i in 1 2 3 4 5 6; do xd mousemove $((PX0 + (X + WIDTH * 3 / 4 - PX0) * i / 6)) $((PY0 + (Y + HEIGHT / 2 - PY0) * i / 6)); sleep 0.05; done
  sleep 0.3
  let_go
  xd mousemove 5 5; sleep 0.2
}
launch "$THREE"
press 1; over 3 after; let_go
gui_check "the Writing Area is on the moved section" shows One
gui_check "the heading's words are selected with the mouse after a drop" selects heading One 17 "0 3 'One'"
gui_check "the line of the field is selected with the mouse after a drop" selects entry 'Edit section text' 44 "1 6 'first'"
printf 'RESULT %-34s %s\n' select-after-a-drop pass
outside_release
gui_check "the heading's words are selected with the mouse after a release outside" selects heading One 17 "0 3 'One'"
gui_check "the line of the field is selected with the mouse after a release outside" selects entry 'Edit section text' 44 "1 6 'first'"
printf 'RESULT %-34s %s\n' select-after-outside-release pass
gui_quit

echo "regress-map-drop: done"
