#!/usr/bin/env bash
# RFC-081 section 3.3, 3.3a, 11.1.5-7 (0.19.0 item 11, PR 2): Quick Actions as the help utility, in the real application.
#
#     bash scripts/gui/regress-quick-actions.sh [door|welcome|read|find|keys|here]...        (all six by default)
#
#   door     the toolbar has a Quick Actions button with its word; pressing it opens the list, Esc closes it.
#   welcome  the welcome page says which key finds any action ("or press Ctrl+P to find any action").
#   read     each action has a line saying what it does and its keys; what cannot run now is listed dimmed with the
#            reason ("There is nothing to undo yet."); with nothing typed the list has "Keys here" and a footer.
#   find     typing a key (ctrl+s) finds its action, and so does a word of what it does (take back finds Undo).
#   keys     "All keyboard shortcuts" shows every key, grouped by where it works.
#   here     "Keys here" lists the keys of the part the keyboard was in when Quick Actions opened (RFC-081 section 13
#            item 4): with the map shown, the Writing Area's keys from the text and the map's from the map.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(door welcome read find keys here)
gui_init
W="$OMRISS_GUI_WORK/quick-actions"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
rm -rf "$W"; mkdir -p "$W"
printf '# One\n\nbody of the first section\n\n## Inside\n\nmore\n' > "$W/doc.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "quick-actions-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$CONF/settings.toml"; }
palette_open() { gui_tree_has "[dialog] 'Quick Actions"; }
palette_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; ! grep -qF -- "[dialog] 'Quick Actions" <<<"$t"; }
has() { gui_tree_has "$1" || fail "$CASE" "$2" "not on the screen: $1"; }

for c in "${cases[@]}"; do
  CASE=$c
  fresh_config
  case "$c" in
    door)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      has "[button] 'Quick Actions" "the toolbar has a Quick Actions button with its word"
      gui_press button 'Quick Actions'
      gui_wait_until "Quick Actions is open" palette_open
      result "$c" "the toolbar's Quick Actions button opens the list" "pass"
      gui_key Escape
      gui_wait_until "Quick Actions is closed" palette_closed
      result "$c" "Esc closes it" "pass"
      gui_quit
      ;;
    welcome)
      gui_launch
      gui_wait_until "the welcome page" gui_tree_has "or press Ctrl+P to find any action"
      result "$c" "the welcome page says: or press Ctrl+P to find any action" "pass"
      gui_quit
      ;;
    read)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      gui_press button 'Quick Actions'
      gui_wait_until "Quick Actions is open" palette_open
      has "Save the document to its file." "Save says what it does"
      has "Ctrl+S" "Save shows its key"
      has "There is nothing to undo yet." "Undo is listed, dimmed, with its reason"
      has "Keys here" "Keys here is listed"
      has "Esc close" "the footer says its own keys"
      result "$c" "each action says what it does and its keys; Undo is dimmed with its reason; Keys here and the footer" "pass"
      gui_quit
      ;;
    find)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      gui_press button 'Quick Actions'
      gui_wait_until "Quick Actions is open" palette_open
      gui_type_into entry 'Search actions' "ctrl s"
      gui_wait_until "Save is found by its key" gui_tree_has "Save the document to its file."
      gui_tree_has "Choose a Markdown or JSON file" && fail "$c" "only what has the key is left" "Open is still listed"
      result "$c" "typing ctrl s (a space is a plus) finds Save, and only what has that key" "pass"
      gui_type_into entry 'Search actions' "take back"
      gui_wait_until "Undo is found by what it does" gui_tree_has "Take back the last change"
      result "$c" "typing 'take back' finds Undo by its description" "pass"
      gui_quit
      ;;
    keys)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      gui_press button 'Quick Actions'
      gui_wait_until "Quick Actions is open" palette_open
      gui_press button 'All keyboard shortcuts'
      gui_wait_until "the keys are listed" gui_tree_has "The Document Map"
      has "The overview" "the overview's keys"
      has "The plain file text" "the plain file text's keys"
      has "Alt+" "the keys of Back and Forward"
      result "$c" "All keyboard shortcuts lists every key, grouped by where it works" "pass"
      gui_quit
      ;;
    here)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      in_writing() { gui_focused_is entry 'Edit section text'; }
      in_map() { gui_focused_within landmark 'Document Map'; }
      gui_wait_until "the keyboard is in the Writing Area" in_writing
      gui_key F1; gui_wait_until "Quick Actions is open" palette_open
      has "The Writing Area" "Keys here lists the Writing Area's keys from the text"
      gui_tree_has "The Document Map" && fail "$c" "from the text" "the map's keys are listed, and the map is only shown"
      result "$c" "from the Writing Area, Keys here lists its keys and not the map's" "pass"
      gui_key Escape; gui_wait_until "Quick Actions is closed" palette_closed
      for _ in 1 2 3; do in_map && break; gui_key shift+F6; sleep 1.2; done
      gui_wait_until "the keyboard is in the Document Map" in_map
      gui_key F1; gui_wait_until "Quick Actions is open" palette_open
      has "The Document Map" "Keys here lists the map's keys from the map"
      gui_tree_has "The Writing Area" && fail "$c" "from the map" "the Writing Area's keys are listed"
      result "$c" "from the Document Map, Keys here lists its keys and not the Writing Area's" "pass"
      gui_quit
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
