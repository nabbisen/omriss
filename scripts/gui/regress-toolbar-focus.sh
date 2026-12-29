#!/usr/bin/env bash
# RFC-080 section 15.2 (0.20.0 item 4, PR 1b): focus is never lost to a toolbar button that leaves, in the real application
# (WebKitGTK).
#
#     bash scripts/gui/regress-toolbar-focus.sh [leaves|returns]...        (both by default)
#
#   leaves   at 125 %, Search has focus; the window is made narrower until Search leaves the toolbar (a text size above 100 %
#            takes buttons away by the toolbar's width). Focus is on Quick Actions' button, where Search is now found: not on
#            the page body, where a keyboard user would lose their place.
#   returns  at 150 %, Settings is pressed and its dialog opens; the window is made narrower until Settings has left; the dialog
#            is closed with Esc. Focus returns to Quick Actions' button, not to the Writing Area.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(leaves returns)
gui_init
W="$OMRISS_GUI_WORK/toolbar-focus"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
printf '# Notes\n\nSome words.\n' > "$W/doc.md"

result() { printf 'RESULT %-8s %-70s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "toolbar-focus-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
x() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
# The window is made WIDTH wide; the page is told by the engine (a resize), and given a moment to lay out.
narrow() { x windowsize --sync "$GUI_X_WINDOW" "$1" 700; sleep 1.5; }
# The toolbar's buttons that are in the accessibility tree: a button that has left is not there.
has_button() { gui_tree_has "[button] '$1"; }
settings_open() { gui_tree_has "[dialog] 'Settings"; }
# Quick Actions' button never leaves, so it is what says the page is there (Save has left in a window this narrow).
settings_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Quick Actions" <<<"$t" && ! grep -qF -- "[dialog] 'Settings" <<<"$t"; }

for c in "${cases[@]}"; do
  rm -rf "$CONF"; mkdir -p "$CONF"
  case "$c" in
    leaves)
      printf 'language = "en"\ntext_size = 125\n' > "$SETTINGS"
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      narrow 1100
      has_button "Search" || fail "$c" "Search is in the toolbar at 125 % in a window of 1100" "$(gui_tree | grep -F '[button]' | head -14 | tr '\n' ' ')"
      gui_focus_node button 'Search'
      narrow 800
      has_button "Search" && fail "$c" "Search has left the toolbar in a window of 800 at 125 %" "it is still a button"
      gui_wait_until "focus is on Quick Actions' button" gui_focused_is button 'Quick Actions' \
        || fail "$c" "focus is on Quick Actions' button" "$(gui_focused)"
      gui_shot "toolbar-focus-leaves"
      result "$c" "Search had focus and left: focus is on Quick Actions' button" "pass"
      gui_quit
      ;;
    returns)
      printf 'language = "en"\ntext_size = 150\n' > "$SETTINGS"
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      narrow 1000
      has_button "Settings" || fail "$c" "Settings is in the toolbar at 150 % in a window of 1000" "$(gui_tree | grep -F '[button]' | head -14 | tr '\n' ' ')"
      gui_press button 'Settings'
      gui_wait_until "the Settings dialog is open" settings_open
      narrow 480
      gui_key Escape
      gui_wait_until "the dialog is closed" settings_closed
      has_button "Settings" && fail "$c" "Settings has left the toolbar in a window of 480 at 150 %" "it is still a button (the window is $(x getwindowgeometry --shell "$GUI_X_WINDOW" | sed -n 's/^WIDTH=//p'))"
      gui_wait_until "focus is on Quick Actions' button" gui_focused_is button 'Quick Actions' \
        || fail "$c" "focus is on Quick Actions' button after the dialog closed" "$(gui_focused)"
      gui_shot "toolbar-focus-returns"
      result "$c" "the dialog closed after Settings had left: focus is on Quick Actions' button" "pass"
      gui_quit
      ;;
    *) gui_abort "unknown case: $c" ;;
  esac
done
echo "all ok"
