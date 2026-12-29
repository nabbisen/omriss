#!/usr/bin/env bash
# RFC-080 section 5.4a (0.19.0 item 10, PR 6): the pictures beside the words of the buttons, in the real application.
#
#     bash scripts/gui/regress-icons.sh [toolbar|lists|names]...        (all by default)
#
#   toolbar  from a screenshot: Open, Save, Search, Settings and Up one level each have a picture drawn first, before
#            the word (a first thing about as wide as it is high, with a gap before the word); Open recent, Save as,
#            Quick Actions and the Back button have none (their first thing is the word).
#   lists    Quick Actions has the same pictures as the buttons (Open, Save and Undo have one; Open recent, New and
#            Save as have none, and the title stands where the others do), and the row menu has them (Rename, Delete).
#   names    the accessibility tree is the words and nothing else: every button is named by its word as it was, and no
#            picture is a node of its own (a picture is aria-hidden: the word is the name).
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(toolbar lists names)
gui_init
W="$OMRISS_GUI_WORK/icons"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
rm -rf "$W"; mkdir -p "$W"
printf '# One\n\nbody of the first section\n\n## Inside\n\nmore\n' > "$W/doc.md"

result() { printf 'RESULT %-8s %-66s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "icons-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$CONF/settings.toml"; }

# first_thing NAME [ROLE]: "W H GAP" of the first thing drawn in the control, from the last screenshot.
first_thing() {
  local box
  box=$(python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "${2:-button}" "$1" box) || return 1
  python3 -I "$GUI_DIR/png_first_ink.py" "$OMRISS_GUI_EVIDENCE/icons-now.png" $box
}
# a picture: about as wide as it is high (a word is wider than a picture), and a gap before what follows it.
is_picture() { local w=${1%% *} rest=${1#* }; local h=${rest%% *} gap=${rest##* }; [ "$w" -ge 11 ] && [ "$w" -le 26 ] && [ "$h" -ge 12 ] && [ "$h" -le 26 ] && [ "$gap" -ge 4 ]; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    toolbar)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      sleep 0.5
      gui_shot "icons-now"
      for name in "Open…" "Save" "Search" "Settings" "Up one level"; do
        got=$(first_thing "$name") || fail "$c" "'$name' is drawn" "no such button, or nothing in it"
        is_picture "$got" || fail "$c" "'$name' has a picture before its word" "its first thing is ${got% *} (wide, high), gap ${got##* }"
        result "$c" "'$name' has a picture before its word (${got%% *} px wide)" "pass"
      done
      for name in "Open recent" "Save As" "Quick Actions"; do
        got=$(first_thing "$name") || fail "$c" "'$name' is drawn" "no such button, or nothing in it"
        is_picture "$got" && fail "$c" "'$name' has none (the table says none)" "its first thing is a picture: $got"
        result "$c" "'$name' has no picture, the word comes first (${got%% *} px wide)" "pass"
      done
      gui_quit
      ;;
    lists)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      gui_key ctrl+p
      gui_wait_until "Quick Actions is open" gui_tree_has "[dialog] 'Quick Actions"
      sleep 0.6
      gui_shot "icons-now"
      for name in "Open… Choose" "Save Save the" "Undo Take back"; do
        got=$(first_thing "$name") || fail "$c" "the row '$name' is drawn" "no such row"
        is_picture "$got" || fail "$c" "the row '$name' has the picture of its button" "its first thing is ${got% *}, gap ${got##* }"
        result "$c" "Quick Actions: the row '${name%% *}' has its picture (${got%% *} px wide)" "pass"
      done
      for name in "Open recent… Pick" "Save As… Save"; do
        got=$(first_thing "$name") || fail "$c" "the row '$name' is drawn" "no such row"
        is_picture "$got" && fail "$c" "the row '$name' has none (the table says none)" "its first thing is a picture: $got"
        result "$c" "Quick Actions: the row '${name%% *}' has none, and its title is where the others' are" "pass"
      done
      # "New" is not a toolbar command (RFC-080 section 15.1 item 2: the toolbar's ten are the first group, and New is under File,
      # below the first screen of the list): it is found by typing its name.
      gui_key n e w
      sleep 0.6
      gui_shot "icons-now"
      for name in "New Start"; do
        got=$(first_thing "$name") || fail "$c" "the row '$name' is drawn" "no such row"
        is_picture "$got" && fail "$c" "the row '$name' has none (the table says none)" "its first thing is a picture: $got"
        result "$c" "Quick Actions: the row '${name%% *}' has none, and its title is where the others' are" "pass"
      done
      gui_key Escape
      gui_wait_until "Quick Actions is closed" bash -c '! python3 -I "'"$GUI_DIR"'/atspi_probe.py" omriss | grep -qF "[dialog] '"'"'Quick Actions"'
      gui_press 'combo box' 'Section actions'
      gui_wait_until "the row menu is open" gui_tree_has "[menu item] 'Rename"
      sleep 0.6
      gui_shot "icons-now"
      for name in "Rename" "Delete"; do
        got=$(first_thing "$name" 'menu item') || fail "$c" "the menu item '$name' is drawn" "no such item"
        is_picture "$got" || fail "$c" "the menu item '$name' has a picture before its word" "its first thing is ${got% *}, gap ${got##* }"
        result "$c" "the row menu: '$name' has its picture (${got%% *} px wide)" "pass"
      done
      gui_quit
      ;;
    names)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      # In the default window (1080 CSS px, text at 100 %) the toolbar has no room for Forward and Back, the first two buttons to
      # leave it (RFC-080 section 15.1 item 1): they are in Quick Actions, found by their words (regress-commands.sh).
      for name in "Open…" "Open recent" "Save'" "Save As" "Undo" "Redo" "Search" "Settings" "Quick Actions" "Up one level"; do
        gui_tree_has "[button] '$name" || fail "$c" "a button is named '$name', as the word says" "$(gui_tree | grep -F '[button]' | head -14 | tr '\n' ' ')"
      done
      for name in "Back" "Forward"; do
        gui_tree_has "[button] '$name" && fail "$c" "'$name' has left the toolbar in the default window, as the order says" "it is still a button"
      done
      result "$c" "every button the toolbar has is named by its word, as it was (Back and Forward have left it)" "pass"
      pictures=$(gui_tree | grep -ciE '\[(image|icon|graphics-symbol|svg)\]' || true)
      [ "$pictures" = 0 ] || fail "$c" "no picture is a node of its own (aria-hidden)" "$pictures nodes: $(gui_tree | grep -iE '\[(image|icon|graphics-symbol|svg)\]' | head -3 | tr '\n' ' ')"
      result "$c" "no picture is a node of the accessibility tree (they are aria-hidden)" "pass"
      gui_quit
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
