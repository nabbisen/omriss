#!/usr/bin/env bash
# RFC-083 §15 items 6 and 7 (0.19.0 item 9, PR 3): Open recent, and the window's size, in the real application.
#
#     bash scripts/gui/regress-open-recent.sh [list|words|size]...      (all three by default)
#
#   list   a document is open and two other files are in the recent list. The toolbar's "Open recent" button
#          and Quick Actions' "Open recent…" open one list, titled and with each file's name and folder; Esc
#          closes it and the focus goes back to the button; choosing a file opens it (the window title says
#          which), and the list is closed.
#   words  with nothing in the list the dialog says "No recent files."; with remembering off it says recent
#          files are not remembered and where to turn it on, and the button there leads to Settings with Recent
#          files open. Neither disappears.
#   size   the window is resized; once it has settled the settings file holds that size, and the next start
#          opens at it. It is also kept when the window is closed in the ordinary way (a close request), not only
#          after a resize settles. Not maximized, so the size it comes back to is the one kept.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(list words size)
gui_init
W="$OMRISS_GUI_WORK/open-recent"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
printf '# Alpha\n\nfirst file\n' > "$W/alpha.md"
printf '# Beta\n\nsecond file\n' > "$W/beta.md"
printf '# Gamma\n\nthird file\n' > "$W/gamma.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "open-recent-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; }
toml_get() { python3 -I -c 'import sys,tomllib; d=tomllib.load(open(sys.argv[1],"rb")); v=d.get(sys.argv[2]); print("<absent>" if v is None else str(v).lower())' "$1" "$2"; }
dialog_open() { gui_tree_has "[dialog] 'Open recent"; }
dialog_closed() {
  local t; t=$(gui_tree 2>/dev/null) || return 1
  grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[dialog] 'Open recent" <<<"$t"
}
x() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
# The window's size, as "WIDTH HEIGHT".
size_now() { x getwindowgeometry --shell "$GUI_X_WINDOW" | sed -n 's/^WIDTH=//p;s/^HEIGHT=//p' | tr '\n' ' ' | sed 's/ $//'; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    list)
      printf 'recent_files = ["%s", "%s"]\n' "$W/beta.md" "$W/gamma.md" > "$SETTINGS"
      gui_launch "$W/alpha.md"
      gui_wait_until "the document is open" gui_tree_has "[button] 'Open recent"
      gui_press button 'Open recent'
      gui_wait_until "the list is open" dialog_open
      gui_tree_has "alpha.md" || fail "$c" "the open document is in the list" "$(gui_tree | head -40)"
      gui_tree_has "beta.md" && gui_tree_has "gamma.md" || fail "$c" "the files are listed" "$(gui_tree | head -40)"
      gui_tree_has "$W" || fail "$c" "each file's folder is written out" "$(gui_tree | head -40)"
      gui_focused_within dialog 'Open recent' || fail "$c" "the focus is inside the list" "$(gui_focused)"
      gui_shot "open-recent-list"
      gui_key Escape
      gui_wait_until "the list is closed" dialog_closed
      gui_wait_until "the focus is back on the button" gui_focused_is button 'Open recent'
      result "$c" "the button opens the list; Esc closes it and the focus returns" "pass"
      gui_key ctrl+p
      gui_wait_until "Quick Actions is open" gui_tree_has "[dialog] 'Quick Actions"
      gui_key --delay 60 O p e n space r e c e n t
      sleep 0.5
      gui_key Return
      gui_wait_until "the list is open" dialog_open
      result "$c" "Quick Actions opens the same list" "pass"
      # Choose beta: it opens, and the list closes.
      gui_press button 'beta.md'
      gui_wait_until "beta.md is open" gui_tree_has "'beta.md — Omriss"
      gui_wait_until "the list is closed" dialog_closed
      gui_tree_has "Edit section text" || fail "$c" "the file is open to edit" "$(gui_tree | head -30)"
      result "$c" "choosing a file opens it" "pass"
      gui_quit
      ;;
    words)
      gui_launch ""
      gui_wait_until "the page is there" gui_tree_has "[button] 'Open recent"
      gui_press button 'Open recent'
      gui_wait_until "the list is open" dialog_open
      gui_tree_has "No recent files." || fail "$c" "an empty list says so" "$(gui_tree | head -30)"
      gui_key Escape
      gui_wait_until "the list is closed" dialog_closed
      result "$c" "an empty list says so, in words" "pass"
      gui_quit
      fresh_config
      printf 'remember_recent = false\nrecent_files = ["%s"]\n' "$W/beta.md" > "$SETTINGS"
      gui_launch "$W/alpha.md"
      gui_wait_until "the document is open" gui_tree_has "[button] 'Open recent"
      gui_press button 'Open recent'
      gui_wait_until "the list is open" dialog_open
      gui_tree_has "Recent files are not remembered. You can turn this on in Settings, Recent files." || fail "$c" "remembering off is said" "$(gui_tree | head -30)"
      gui_tree_has "beta.md" && fail "$c" "a list the file still holds is not shown" "beta.md is on the page"
      gui_shot "open-recent-off"
      gui_press button 'Open Settings'
      gui_wait_until "Settings is open" gui_tree_has "[dialog] 'Settings"
      gui_wait_until "Recent files is open" gui_tree_has "[toggle button] 'Remember recently opened files: Off"
      result "$c" "remembering off is said, with a way to Settings and its switch" "pass"
      gui_quit
      ;;
    size)
      gui_launch "$W/alpha.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      before=$(size_now)
      x windowsize --sync "$GUI_X_WINDOW" 900 620
      sleep 2.5
      now=$(size_now)
      [ "$now" = "900 620" ] || fail "$c" "the window took the size asked for" "asked 900 620, it is $now (was $before)"
      gui_wait_until "the settings hold the size" grep -q 'window_size = \[900, 620\]' "$SETTINGS"
      [ "$(toml_get "$SETTINGS" window_maximized)" = false ] || [ "$(toml_get "$SETTINGS" window_maximized)" = "<absent>" ] || fail "$c" "not maximized" "$(cat "$SETTINGS")"
      result "$c" "a resize that settled is kept: window_size = [900, 620]" "pass"
      gui_quit
      gui_launch "$W/alpha.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      now=$(size_now)
      [ "$now" = "900 620" ] || fail "$c" "the next start opens at the kept size" "it opens at $now"
      result "$c" "the next start opens at 900 620" "pass"
      # A close request (what the window's close button sends): the size is written then, without waiting.
      x windowsize --sync "$GUI_X_WINDOW" 820 560
      DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/x_delete_window.py" "$GUI_X_WINDOW"
      gui_wait_until "omriss has exited" gui__no_process
      grep -q 'window_size = \[820, 560\]' "$SETTINGS" || fail "$c" "a close writes the size" "$(cat "$SETTINGS")"
      GUI_PID=""; GUI_X_WINDOW=""
      gui_launch "$W/alpha.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      now=$(size_now)
      [ "$now" = "820 560" ] || fail "$c" "after a close the next start opens at that size" "it opens at $now"
      result "$c" "closed with the window's own close: 820 560 is kept and used" "pass"
      gui_quit
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
result "all" "${cases[*]}" "ok"
