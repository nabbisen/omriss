#!/usr/bin/env bash
# RFC-080 section 15.14 (PR 4), Linux: at the largest sizes (175 and 200 %), in the smallest window (540 px wide), Quick Actions and
# the Settings dialog open INSIDE the window, in the real application (WebKitGTK). What is read is where parts are on the screen, from
# the accessibility tree (extents), as the layout check reads boxes in Chromium: the window is at 0,0 of the private display and is 540 px
# wide, so a node is inside it when its left edge is at least 0 and its right edge at most 540.
#
#     bash scripts/gui/regress-sizes.sh [quick|settings]...        (both by default)
#
#   quick     the toolbar at this size has only Quick Actions' button (the rest has left it, RFC-080 section 15.2); pressing it opens the
#             list, and its search field and two of its rows (one that can run and one that cannot) are inside the window.
#   settings  Settings is reached through Quick Actions (its button has left the toolbar, which is how it is meant to be at this size);
#             the dialog opens, and is inside the window: its heading, with the dialog's own padding (1.75 rem each side) on both sides of
#             it, is inside the window. That is what the dialog's box being inside the window means here: the page's dialog is the
#             full-window overlay, so it has no extents of its own. The five text sizes, the Reset button and Close are inside too.
#
# Red on a build before PR 4's style sheet (a dialog's floor of 20 rem is 560 px at 175 % and 640 px at 200 %, wider than the window):
# `settings` fails at both sizes, the heading's left edge being 7 px at 200 % where the padding alone is 56.
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(quick settings)
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this check needs the private session (its own display and accessibility bus)"
W="$OMRISS_GUI_WORK/sizes"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
printf '# One\n\nbody of the first section\n\n## Inside\n\nmore\n' > "$W/doc.md"
WIDTH=540; HEIGHT=360

result() { printf 'RESULT %-9s %-78s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "sizes-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
xd() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
# Where a node is on the screen: X Y WIDTH HEIGHT.
box() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "$1" "$2" box; }
palette_open() { gui_tree_has "[dialog] 'Quick Actions"; }
settings_open() { gui_tree_has "[dialog] 'Settings'"; }

# start PERCENT: the application at that text size, in English, in a window 540 px wide.
start() {
  rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\ntext_size = %s\n' "$1" > "$SETTINGS"
  gui_launch "$W/doc.md"
  gui_wait_until "the page is there" gui_tree_has "[button] 'Quick Actions"
  xd windowsize --sync "$GUI_X_WINDOW" "$WIDTH" "$HEIGHT"; sleep 2
  local geometry; geometry=$(xd getwindowgeometry --shell "$GUI_X_WINDOW" | tr '\n' ' ')
  case "$geometry" in *"X=0 "*"Y=0 "*"WIDTH=$WIDTH "*) ;; *) fail "$c" "the window is $WIDTH px wide at 0,0" "$geometry" ;; esac
}
# inside LABEL ROLE NAME [PAD]: the node's left edge is at least PAD (0 by default) and its right edge at most the window's less PAD.
inside() {
  local x y w h pad=${4:-0}
  read -r x y w h < <(box "$2" "$3") || fail "$c" "$1 is on the screen" "no $2 '$3' in the tree"
  [ -n "${x:-}" ] || fail "$c" "$1 is on the screen" "no $2 '$3' in the tree"
  if [ "$x" -ge "$pad" ] && [ $((x + w)) -le $((WIDTH - pad)) ]; then
    result "$c" "$1: x $x to $((x + w)) is inside 0 to $WIDTH${4:+ with $pad px of padding each side}" pass
  else
    fail "$c" "$1: inside the window of $WIDTH px${4:+ with $pad px of padding each side}" "x $x to $((x + w))"
  fi
}

for c in "${cases[@]}"; do
  for percent in 175 200; do
    CASE="$c $percent"
    pad=$(python3 -I -c "print(round(1.75 * 16 * $percent / 100))")
    start "$percent"
    gui_tree_has "[button] 'Settings" && fail "$c" "at $percent % the toolbar has only Quick Actions' button" "Settings is still in it"
    gui_press button 'Quick Actions'
    gui_wait_until "Quick Actions is open" palette_open || fail "$c" "the button opens Quick Actions at $percent %" "none"
    case "$c" in
      quick)
        inside "$percent %: Quick Actions' search field" entry 'Search actions'
        inside "$percent %: a row that can run (Open…)" button 'Open… Choose'
        inside "$percent %: a row that cannot (Redo)" button 'Redo Bring back'
        gui_key Escape
        ;;
      settings)
        gui_press button 'Settings Change' || fail "$c" "the Settings row of Quick Actions is pressed" "no such row"
        gui_wait_until "the Settings dialog is open" settings_open || fail "$c" "Quick Actions opens Settings at $percent %" "none"
        sleep 1
        inside "$percent %: the Settings heading, and the dialog's padding round it" heading 'Settings' "$pad"
        for size in 'Normal (100%)' 'Large (125%)' 'Extra large (150%)' 'Very large (175%)' 'Largest (200%)'; do
          inside "$percent %: the choice $size" 'radio button' "$size"
        done
        inside "$percent %: Reset to defaults" button 'Reset to defaults'
        inside "$percent %: Close" button 'Close'
        gui_key Escape
        ;;
    esac
    gui_quit
  done
done
