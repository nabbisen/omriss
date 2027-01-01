#!/usr/bin/env bash
# RFC-081 section 3.6, 11.1.4, 12.1 (0.19.0 item 11, PR 3): the keys the study decided, and moving between the
# parts of the window, in the real application.
#
#     bash scripts/gui/regress-keys.sh [help|areas|map|settings|size|goto|cards|menu]...        (all eight by default)
#
#   help      F1 opens Quick Actions at "Keys here"; F1 inside it keeps it open at the keys; Esc closes it.
#   areas     F6 goes toolbar -> Document Map -> Writing Area -> toolbar, round; Shift+F6 the other way.
#   map       F9 hides the Document Map, and shows it again; hiding it from inside it puts the keyboard in the
#             Writing Area.
#   settings  Ctrl+, opens Settings.
#   size      Ctrl++ (and Ctrl+=) make the text larger by one size, Ctrl+- smaller, Ctrl+0 normal; each press says
#             the size in the status bar; past the largest it says so.
#   goto      "Go to the Document Map" from Quick Actions shows a hidden map and puts the keyboard in it; "Go to the
#             Writing Area" and "Go to the toolbar" work from anywhere.
#   cards     in the overview Down moves the keyboard with the highlight, and Space on a card opens it; and the first
#             Down after coming back to the overview moves it again (RFC-081 section 13 item 3).
#   menu      with a section's row menu open, F9, F1 and Ctrl+, do nothing (the map stays shown, nothing opens over
#             the menu), and Esc closes the menu (RFC-081 section 13 item 2).
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(help areas map settings size goto cards menu)
gui_init
W="$OMRISS_GUI_WORK/keys"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
rm -rf "$W"; mkdir -p "$W"
printf '# One\n\nbody of the first section\n\n## Inside\n\nmore\n' > "$W/doc.md"
printf '# One\n\na\n\n# Two\n\nb\n\n# Three\n\nc\n' > "$W/three.md"

result() { printf 'RESULT %-8s %-66s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "keys-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$CONF/settings.toml"; }
palette_open() { gui_tree_has "[dialog] 'Quick Actions"; }
palette_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; ! grep -qF -- "[dialog] 'Quick Actions" <<<"$t"; }
settings_open() { gui_tree_has "[dialog] 'Settings"; }
# Where the keyboard is: the toolbar, the Document Map, or the Writing Area (its text field, or a card).
in_toolbar() { gui_focused_within 'tool bar' 'Toolbar'; }
in_map() { gui_focused_within landmark 'Document Map'; }
in_writing() { gui_focused_is entry 'Edit section text'; }
map_hidden() { gui_tree_has "[button] 'Show Document Map"; }
map_shown() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[button] 'Show Document Map" <<<"$t"; }
width() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss button 'Save' | cut -d' ' -f1; }
page() { gui_launch "$1"; gui_wait_until "the page is there" gui_tree_has "[button] 'Save"; sleep 0.5; }
to_writing() { gui_press button 'Document' >/dev/null 2>&1 || true; }

for c in "${cases[@]}"; do
  CASE=$c
  fresh_config
  case "$c" in
    help)
      page "$W/doc.md"
      gui_key F1
      gui_wait_until "Quick Actions is open" palette_open
      gui_tree_has "Keys here" || fail "$c" "F1 opens at the keys" "no 'Keys here' on the screen"
      gui_tree_has "Ctrl+S" && gui_tree_has "Esc close" || fail "$c" "the keys are listed" "no keys on the screen"
      result "$c" "F1 opens Quick Actions with the keys that work here" "pass"
      gui_key F1; sleep 0.6
      palette_open || fail "$c" "F1 inside Quick Actions" "it closed"
      result "$c" "F1 inside it keeps it open" "pass"
      gui_key Escape
      gui_wait_until "Quick Actions is closed" palette_closed
      result "$c" "Esc closes it" "pass"
      gui_quit
      ;;
    areas)
      page "$W/doc.md"
      gui_wait_until "the keyboard is in the Writing Area" in_writing
      gui_key F6;       gui_wait_until "F6: the keyboard is in the toolbar" in_toolbar
      result "$c" "F6 goes from the Writing Area to the toolbar" "pass"
      gui_key F6;       gui_wait_until "F6: the keyboard is in the Document Map" in_map
      result "$c" "F6 goes on to the Document Map" "pass"
      gui_key F6;       gui_wait_until "F6: the keyboard is in the Writing Area" in_writing
      result "$c" "F6 goes on to the Writing Area" "pass"
      gui_key F6;       gui_wait_until "F6: round to the toolbar" in_toolbar
      result "$c" "F6 goes round to the toolbar" "pass"
      gui_key shift+F6; gui_wait_until "Shift+F6: the keyboard is in the Writing Area" in_writing
      result "$c" "Shift+F6 goes back round to the Writing Area" "pass"
      gui_key shift+F6; gui_wait_until "Shift+F6: the keyboard is in the Document Map" in_map
      result "$c" "Shift+F6 goes back to the Document Map" "pass"
      gui_quit
      ;;
    map)
      page "$W/doc.md"
      gui_key F9; gui_wait_until "the map is hidden" map_hidden
      result "$c" "F9 hides the Document Map" "pass"
      gui_key F9; gui_wait_until "the map is shown" map_shown
      result "$c" "F9 shows it again" "pass"
      gui_key F6; gui_wait_until "in the toolbar" in_toolbar
      gui_key F6; gui_wait_until "in the Document Map" in_map
      gui_key F9; gui_wait_until "the map is hidden" map_hidden
      gui_wait_until "the keyboard went to the Writing Area" in_writing
      result "$c" "F9 inside the map hides it and the keyboard goes to the Writing Area" "pass"
      gui_quit
      ;;
    settings)
      page "$W/doc.md"
      gui_key ctrl+comma
      gui_wait_until "Settings is open" settings_open
      result "$c" "Ctrl+, opens Settings" "pass"
      gui_key Escape
      gui_wait_until "Settings is closed" gui_tree_has "[button] 'Save"
      gui_quit
      ;;
    size)
      page "$W/doc.md"
      w0=$(width)
      gui_key ctrl+equal; gui_wait_until "Text size: Large" gui_tree_has "Text size: Large (125%)"
      w1=$(width)
      [ "$w1" -gt "$w0" ] || fail "$c" "Ctrl+= makes the page larger" "Save is $w0 px wide, then $w1"
      result "$c" "Ctrl+= makes the text larger: the status says Large (125%), Save $w0 -> $w1 px" "pass"
      gui_key ctrl+equal; gui_wait_until "Text size: Extra large" gui_tree_has "Text size: Extra large (150%)"
      gui_key ctrl+equal; gui_wait_until "Text size: Very large" gui_tree_has "Text size: Very large (175%)"
      gui_key ctrl+equal; gui_wait_until "Text size: Largest" gui_tree_has "Text size: Largest (200%)"
      gui_key ctrl+equal; gui_wait_until "the largest" gui_tree_has "This is already the largest text size."
      result "$c" "past the largest (200 %) it says so" "pass"
      gui_key ctrl+minus; gui_wait_until "Text size: Very large again" gui_tree_has "Text size: Very large (175%)"
      result "$c" "Ctrl+- makes it smaller by one size" "pass"
      gui_key ctrl+0; gui_wait_until "Text size: Normal" gui_tree_has "Text size: Normal (100%)"
      [ "$(width)" = "$w0" ] || fail "$c" "Ctrl+0 puts it back" "Save is $(width) px wide, not $w0"
      result "$c" "Ctrl+0 puts it back to normal: Save is $w0 px again" "pass"
      gui_key ctrl+minus; gui_wait_until "the smallest" gui_tree_has "This is already the smallest text size."
      result "$c" "past the smallest it says so" "pass"
      gui_key ctrl+plus; gui_wait_until "Text size: Large by Ctrl++" gui_tree_has "Text size: Large (125%)"
      result "$c" "Ctrl++ (with Shift, on this keyboard) makes it larger too" "pass"
      gui_quit
      ;;
    goto)
      page "$W/doc.md"
      gui_key F9; gui_wait_until "the map is hidden" map_hidden
      gui_key ctrl+p; gui_wait_until "Quick Actions is open" palette_open
      gui_type_into entry 'Search actions' "go to the document map"
      gui_press button 'Go to the Document Map'
      gui_wait_until "the map is shown" map_shown
      gui_wait_until "the keyboard is in the map" in_map
      result "$c" "Go to the Document Map shows a hidden map and puts the keyboard in it" "pass"
      gui_key ctrl+p; gui_wait_until "Quick Actions is open" palette_open
      gui_type_into entry 'Search actions' "go to the writing"
      gui_press button 'Go to the Writing Area'
      gui_wait_until "the keyboard is in the Writing Area" in_writing
      result "$c" "Go to the Writing Area puts the keyboard in the text" "pass"
      gui_key ctrl+p; gui_wait_until "Quick Actions is open" palette_open
      gui_type_into entry 'Search actions' "go to the toolbar"
      gui_press button 'Go to the toolbar'
      gui_wait_until "the keyboard is in the toolbar" in_toolbar
      result "$c" "Go to the toolbar puts the keyboard on the toolbar" "pass"
      gui_quit
      ;;
    cards)
      page "$W/three.md"
      gui_press button 'Document'; sleep 0.6
      gui_tree_has "Up one level" || true
      gui_key Escape; sleep 0.6
      gui_wait_until "the overview is shown" gui_tree_has "[button] 'H1"
      gui_focus_node button 'H1 One' 2>/dev/null || true
      gui_key Down; sleep 0.6
      gui_wait_until "the keyboard is on the second card" gui__node_focused button 'H1 Two'
      result "$c" "Down moves the keyboard with the highlight to the next card" "pass"
      gui_key space; sleep 0.8
      gui_wait_until "Two is open" gui_tree_has "[entry] 'Edit section text'"
      result "$c" "Space on the selected card opens it, as Enter does" "pass"
      # Back to the overview, a new pane: its first Down moves the keyboard as the first one did.
      gui_press button 'Up one level'; sleep 0.6
      gui_wait_until "the overview is shown again" gui_tree_has "[button] 'H1"
      # The highlight is still on Two (the button does not reset it); Down moves it, and the keyboard, to Three.
      gui_focus_node button 'H1 Two' 2>/dev/null || true
      gui_key Down; sleep 0.6
      gui_wait_until "the keyboard is on the third card" gui__node_focused button 'H1 Three'
      result "$c" "the first Down after returning to the overview moves the keyboard too" "pass"
      gui_quit
      ;;
    menu)
      page "$W/doc.md"
      # The row menu of the first section: opened by its button, in the Document Map.
      gui_focus_node 'combo box' 'Section actions'; sleep 0.5
      gui_key Return
      gui_wait_until "the row menu is open" gui_tree_has "[menu item] 'Move"
      for k in F9 F1 ctrl+comma; do
        gui_key "$k"; sleep 0.8
        map_shown || fail "$c" "$k with the row menu open" "the map is hidden"
        palette_open && fail "$c" "$k with the row menu open" "Quick Actions opened over the menu"
        settings_open && fail "$c" "$k with the row menu open" "Settings opened over the menu"
        gui_tree_has "[menu item] 'Move" || fail "$c" "$k with the row menu open" "the menu closed"
      done
      result "$c" "F9, F1 and Ctrl+, do nothing while the row menu is open" "pass"
      gui_key Escape; sleep 0.6
      gui_tree_has "[menu item] 'Move" && fail "$c" "Esc" "the menu is still open"
      gui_key F9; gui_wait_until "F9 hides the map once the menu is closed" map_hidden
      result "$c" "Esc closes the menu, and then F9 acts again" "pass"
      gui_quit
      ;;
  esac
done
