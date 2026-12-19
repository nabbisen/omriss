#!/usr/bin/env bash
# RFC-090 §16.5, §17.1: after a Move from a row's menu, the keyboard is on the **moved section's** own
# ⋯ and the Writing Area is still on that section.
#
#     bash scripts/gui/regress-map-move.sh
#
# The ⋯ buttons all have one name, so which one has the keyboard is read by using it: Enter opens its
# menu, which opens its section, and the heading of the Writing Area says which that is. Before 0.19.0
# the focus went back to the button at the old place, which by then was another section's.
#
#   1. Move down: One goes after Two; Enter then opens One again.
#   2. Move inside previous, on a section whose new place is a closed branch: the branch opens, and
#      Enter opens the moved section.
#   3. Undo of that move, and Redo (RFC-090 §18): the Writing Area stays on the section that was moved.
#      Before, it showed whichever section had taken the old id's place.
#   4. The neighbour (RFC-090 §19): Two moves down past One; the Writing Area is on One, whose id changed with the
#      move; Undo, and Redo: it stays on One. Before, it showed Two.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init

W="$OMRISS_GUI_WORK/map-move"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
printf '# One\n\nfirst\n\n# Two\n\nsecond\n\n# Three\n\nthird\n' > "$doc"
holds() { python3 -I -c 'import sys; sys.exit(0 if open(sys.argv[1], "rb").read() == sys.argv[2].encode() else 1)' "$doc" "$1"; }
shows() { gui_tree_has "[heading] '$1"; }
menu_is_open() { gui_tree_has "[menu item] 'Move"; }

gui_launch "$doc" >/dev/null
gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
sleep 1

# 1. The first row's ⋯, from the keyboard.
gui_focus_node 'combo box' 'Section actions'; sleep 0.5
gui_key Return; gui_wait_until "One's menu" menu_is_open
gui_focus_node 'menu item' 'Move down'; sleep 0.3
gui_key Return; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "One moved after Two" holds $'# Two\n\nsecond\n\n# One\n\nfirst\n\n# Three\n\nthird\n'
gui_check "the Writing Area is still on One" shows One
gui_key Return; gui_wait_until "a menu again" menu_is_open
sleep 0.8
gui_check "the keyboard was on One's own ⋯" shows One
printf 'RESULT %-34s %s\n' move-down pass
gui_key Escape; sleep 1

# 2. The third row's ⋯ (Three), into the section before it.
gui_focus_node 'combo box' 'Section actions'; sleep 0.3
gui_key Tab; gui_key Tab; sleep 0.5
gui_key Return; gui_wait_until "Three's menu" menu_is_open
sleep 0.5
gui_check "it is Three's menu" shows Three
gui_focus_node 'menu item' 'Move inside previous'; sleep 0.3
gui_key Return; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Three is inside One" holds $'# Two\n\nsecond\n\n# One\n\nfirst\n\n## Three\n\nthird\n'
gui_check "the Writing Area is still on Three" shows Three
gui_key Return; gui_wait_until "a menu again" menu_is_open
sleep 0.8
gui_check "the keyboard was on Three's own ⋯" shows Three
printf 'RESULT %-34s %s\n' move-inside-closed-branch pass

# 3. Undo and Redo of the move just made: Three is the section moved, and it stays on screen.
gui_key Escape; sleep 1
gui_check "the Writing Area is on Three before Undo" shows Three
gui_key ctrl+z; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Undo put Three back after One" holds $'# Two\n\nsecond\n\n# One\n\nfirst\n\n# Three\n\nthird\n'
gui_check "the Writing Area is still on Three after Undo" shows Three
printf 'RESULT %-34s %s\n' undo-of-a-move pass
gui_key ctrl+y; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Redo put Three inside One again" holds $'# Two\n\nsecond\n\n# One\n\nfirst\n\n## Three\n\nthird\n'
gui_check "the Writing Area is still on Three after Redo" shows Three
printf 'RESULT %-34s %s\n' redo-of-a-move pass

# 4. A section whose id changes: Two goes down past One, then the view is on One, and Undo and Redo leave it there.
gui_focus_node 'combo box' 'Section actions'; sleep 0.3
gui_key Return; gui_wait_until "Two's menu" menu_is_open
sleep 0.5
gui_check "it is Two's menu" shows Two
gui_focus_node 'menu item' 'Move down'; sleep 0.3
gui_key Return; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Two moved after One" holds $'# One\n\nfirst\n\n## Three\n\nthird\n# Two\n\nsecond\n\n'
gui_focus_node 'combo box' 'Section actions'; sleep 0.3
gui_key Return; gui_wait_until "One's menu" menu_is_open
sleep 0.5
gui_check "it is One's menu" shows One
gui_key Escape; sleep 1
gui_key ctrl+z; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Undo put Two back first" holds $'# Two\n\nsecond\n\n# One\n\nfirst\n\n## Three\n\nthird\n'
gui_check "the Writing Area is still on One after Undo" shows One
printf 'RESULT %-34s %s\n' undo-with-a-neighbour pass
gui_key ctrl+y; sleep 1.5
gui_key ctrl+s; sleep 1.5
gui_check "Redo put Two last again" holds $'# One\n\nfirst\n\n## Three\n\nthird\n# Two\n\nsecond\n\n'
gui_check "the Writing Area is still on One after Redo" shows One
printf 'RESULT %-34s %s\n' redo-with-a-neighbour pass

echo "regress-map-move: done"
