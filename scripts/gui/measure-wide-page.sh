#!/usr/bin/env bash
# RFC-080 section 15.5 (PR 1e): does the page of the real application (WebKitGTK) slide sideways, or is it wider than its window,
# at the text sizes that are offered, with Wrap long lines on and off and a long line typed? A measurement: it records, and judges
# nothing.
#
#     bash scripts/gui/measure-wide-page.sh [en|ja]...        (both by default)
#
# For each language, text size (100, 125, 150 %) and Wrap long lines (on, off): the application opens a file whose section is one long
# line, the caret goes to the end of the line (Ctrl+End, Up, End), twenty letters are typed there, and then, in the window it opens in and in the
# window made 864, 720 and 540 px wide (the default window at an operating system factor of 1.25 and 1.5, and the layout check's smallest),
# it records where Quick Actions' button and the field are on the screen (accessibility extents), and takes a screenshot.
#
# The page's own scroll is not readable from outside the engine. What is read is where its parts are: the window is at 0,0 of the
# display, so a toolbar that is as wide as the window has Quick Actions' right edge a fixed gap inside the window's right edge, and a page
# that had slid sideways by N px has it N px further left, with the toolbar's own left edge at -N. That gap is printed ("gap"); the
# same gap read in a window that cannot slide (the page is as wide as the window) is the reference, and so is the layout check's.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

langs=("$@"); [ ${#langs[@]} -gt 0 ] || langs=(en ja)
gui_init
W="$OMRISS_GUI_WORK/wide-page"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
trap 'gui__cleanup' EXIT
x() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }

# One section, one line of about 5000 letters and spaces.
words='lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. '
line=""; for _ in $(seq 1 55); do line+="$words"; done
printf '# Wide\n\n%s\n' "$line" > "$W/wide.md"

# The window's size on the display, as "WIDTH HEIGHT".
window_size() { x getwindowgeometry --shell "$GUI_X_WINDOW" | sed -n 's/^WIDTH=//p;s/^HEIGHT=//p' | tr '\n' ' '; }
# Where a node is on the screen: X Y WIDTH HEIGHT.
box() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "$1" "$2" box; }

for lang in "${langs[@]}"; do
  case "$lang" in
    en) field='Edit section text'; quick='Quick Actions' ;;
    ja) field=$(printf '\u30BB\u30AF\u30B7\u30E7\u30F3\u30C6\u30AD\u30B9\u30C8\u3092\u7DE8\u96C6')
        quick=$(printf '\u30AF\u30A4\u30C3\u30AF\u30A2\u30AF\u30B7\u30E7\u30F3') ;;
    *) gui_abort "unknown language: $lang" ;;
  esac
  for percent in 100 125 150; do
    for wrap in true false; do
      rm -rf "$CONF"; mkdir -p "$CONF"
      printf 'language = "%s"\ntext_size = %s\nline_wrap = %s\n' "$lang" "$percent" "$wrap" > "$SETTINGS"
      gui_launch "$W/wide.md"
      gui_wait_until "the editor is there" gui_tree_has "[entry] '$field"
      gui_focus_node entry "$field"; sleep 0.3
      # The end of the text is on the line after the long one (the section ends with a line end): up, and to the end of that line.
      gui_key_retry 3 ctrl+End
      gui_key Up; gui_key End
      gui__xtype "$GUI_X_WINDOW" "xxxxxxxxxxxxxxxxxxxx"
      sleep 1
      for size in default "864 576" "720 480" "540 360"; do
        if [ "$size" != default ]; then x windowsize --sync "$GUI_X_WINDOW" $size; sleep 1.5; fi
        read -r ww wh <<<"$(window_size)"
        qa=$(box button "$quick") || qa="none"
        fx=$(box entry "$field") || fx="none"
        qa_right="-"; gap="-"
        if [ "$qa" != none ]; then read -r qx qy qw qh <<<"$qa"; qa_right=$((qx + qw)); gap=$((ww - qa_right)); fi
        name="wide-page-$lang-$percent-wrap-$wrap-$ww"
        gui_shot "$name"
        printf 'RECORD %s %s%% wrap=%s window=%sx%s quick_actions[x y w h]=[%s] right=%s gap=%s field[x y w h]=[%s]\n' \
          "$lang" "$percent" "$wrap" "$ww" "$wh" "$qa" "$qa_right" "$gap" "$fx"
      done
      gui_quit
    done
  done
done
echo "all recorded"
