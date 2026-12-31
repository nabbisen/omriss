#!/usr/bin/env bash
# RFC-080 section 15.1 item 4 (PR 3), Linux: the messages that wait for the reader stand beside the work, in the real application
# (WebKitGTK), read from outside as an assistive technology reads them (the accessibility tree), and driven with the real keyboard and
# pointer (xdotool on the private display). A failed save is made the way a person meets one: the file is replaced by a folder while
# the document is open, and the save, after the question about the changed file, cannot replace it.
#
#     bash scripts/gui/regress-messages.sh [beside|save-as|dismiss|panel|order]...        (all five by default)
#
#   beside   the failed save's message, its Save As and its Dismiss are in the Writing Area's landmark, above the field, in the
#            tree before the section's heading, with the assertive live region it had; the Status bar landmark holds none of them.
#   save-as  the Save As of the message (the real pointer) opens the chooser; the document is saved where it is told, and the message
#            goes with the successful save.
#   dismiss  the Dismiss of the message (the real pointer) takes the message away; the document is still unsaved, and nothing else
#            was done.
#   panel    in a narrow window with the Map open as a panel, a message that arrives is in the tree, announced, and reached by the
#            keyboard: Tab from the panel, and Shift+Tab from the field after F6. And it is never covered (RFC-080 section 15.10): the
#            panel starts where the message ends, and Dismiss is pressed with the pointer while the panel is open.
#   order    the three kinds at once (a settings notice from the start, the structure notice, the failed save): newest first.
#
# Red on a build before PR 3: the first step fails (the message is in the Status bar landmark, below the work).
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(beside save-as dismiss panel order)
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this check needs the private session (its own display and accessibility bus)"
W="$OMRISS_GUI_WORK/messages"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
TWO=$'# One\n\nfirst\n\n# Two\n\nsecond\n'
SAID="save here"            # the words of the failed save's message (error.save_failed)

result() { printf 'RESULT %-8s %-76s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "messages-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
xd() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool "$@"; }
within() { python3 -W ignore -I "$GUI_DIR/atspi_within.py" omriss "$@"; }   # LANDMARK ROLE NAME box|state|press|live
box() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss "$1" "$2" box; }
fresh() { # a document, and a settings file that says English
  rm -rf "$doc"; printf '%s' "$TWO" > "$doc"; rm -rf "$W/other"; mkdir -p "$W/other"
  rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"
}
start() { gui_launch "$doc" >/dev/null; gui_wait_until "the page is there" gui_tree_has "[button] 'Save"; sleep 1; }
said() { gui_tree_has "$SAID"; }
# click_at X Y W H: the real pointer, at the middle of the box.
click_box() { local x y w h; read -r x y w h <<<"$1"; [ -n "${x:-}" ] || return 1; xd mousemove $((x + w / 2)) $((y + h / 2)); sleep 0.2; xd click 1; sleep 0.8; }
resize() { xd windowsize --sync "$GUI_X_WINDOW" "$1" 700; sleep 1.5; }
panel_open() { gui_tree_has "[landmark] 'Document Map'"; }
# The announcer (RFC-080 section 15.10): the words an assertive live region of the page holds. The rows are not live; the announcer is.
announced() { python3 -W ignore -I "$GUI_DIR/atspi_live.py" omriss | grep -F -- "live=assertive " | grep -qF -- "$1"; }
# where PHRASE: "X Y W H ORDINAL": the phrase's place on the screen and in the tree.
where() { python3 -W ignore -I "$GUI_DIR/atspi_where.py" omriss "$1"; }
# The save that cannot be made: the file is replaced by a folder under the open document, the document is changed, and the save is
# asked for; the question about a file that changed is answered with Overwrite, and the write cannot replace a folder.
swap_for_a_folder() { rm -f "$doc"; mkdir "$doc"; printf 'x' > "$doc/x"; }
change() { gui_type_into entry 'Edit section text' "typed here "; }
save_and_overwrite() {
  gui_key ctrl+s; gui_wait_until "the question about the changed file" gui_tree_has "[button] 'Overwrite'"
  gui_press button Overwrite
  gui_wait_until "the message that the save failed" said
}
fail_a_save() { start; change; swap_for_a_folder; save_and_overwrite; }
# line_of TEXT: the first line of the tree that holds TEXT (the order the tree is read in).
# The page's own text node (the document's, which holds everything the page says in one line) is not a place: its line is left out.
line_of() { gui_tree | grep -nF -- "$1" | grep -v "focusable text=" | head -1 | cut -d: -f1; }

for c in "${cases[@]}"; do
  fresh
  case "$c" in
    beside)
      fail_a_save
      area=$(within "Writing Area" "button" "Dismiss" box) || fail "$c" "Dismiss is in the Writing Area" "$(gui_tree | grep -n 'Dismiss\|landmark' | head)"
      save_as=$(within "Writing Area" "button" "Save As" box) || fail "$c" "Save As is in the Writing Area" "none"
      within "Status bar" "button" "Dismiss" box >/dev/null 2>&1 && fail "$c" "the Status bar holds no Dismiss" "it does"
      within "Status bar" "button" "Save As" box >/dev/null 2>&1 && fail "$c" "the Status bar holds no Save As" "it does"
      result "$c" "Save As and Dismiss are in the Writing Area, and none is in the Status bar" pass
      crumbs=$(box landmark 'Section path') || fail "$c" "the page has its breadcrumb" "none"
      read -r _ cy _ ch <<<"$crumbs"; read -r _ my _ _ <<<"$area"
      [ "$my" -ge $((cy + ch - 1)) ] || fail "$c" "the message is under the breadcrumb" "the breadcrumb ends at $((cy + ch)), the message starts at $my"
      field=$(box entry 'Edit section text')
      read -r _ dy _ dh <<<"$area"; read -r _ fy _ _ <<<"$field"
      [ $((dy + dh)) -le "$fy" ] || fail "$c" "the message is above the field" "Dismiss ends at $((dy + dh)), the field starts at $fy"
      msg=$(line_of "$SAID"); head=$(line_of "[heading] 'One'")
      [ -n "$msg" ] && [ -n "$head" ] && [ "$msg" -lt "$head" ] || fail "$c" "the message is before the section's heading in the tree" "message at $msg, heading at $head"
      result "$c" "the message is above the field and before the heading, under the breadcrumb" pass
      live=$(within "Writing Area" "button" "Dismiss" live)
      [ "$live" = "-" ] || fail "$c" "the message's row is not a live region (a row comes and goes with the view: the announcer says it)" "live=$live"
      announced "$SAID" || fail "$c" "the announcer, an assertive live region that is not in a pane, holds the message's words" "$(python3 -W ignore -I "$GUI_DIR/atspi_live.py" omriss | head -3)"
      result "$c" "the row is plain, and the announcer (assertive, outside the pane) holds the message's words" pass
      gui_shot "messages-beside"
      gui_quit
      ;;
    save-as)
      fail_a_save
      click_box "$(within "Writing Area" "button" "Save As" box)" || fail "$c" "press the message's Save As" "no button"
      gui_choose_file "$W/other/moved.md" "moved.md"
      gui_wait_until "the document is saved there" grep -q "typed here" "$W/other/moved.md"
      gui_wait_until "the message went with the save" bash -c "! python3 -I '$GUI_DIR/atspi_probe.py' omriss | grep -qF -- '$SAID'"
      result "$c" "Save As from the message saved the document, and the message went" pass
      gui_quit
      ;;
    dismiss)
      fail_a_save
      click_box "$(within "Writing Area" "button" "Dismiss" box)" || fail "$c" "press the message's Dismiss" "no button"
      gui_wait_until "the message is gone" bash -c "! python3 -I '$GUI_DIR/atspi_probe.py' omriss | grep -qF -- '$SAID'"
      gui_tree_has "Unsaved" || fail "$c" "the document is still unsaved" "no 'Unsaved'"
      [ -d "$doc" ] || fail "$c" "nothing was written" "the folder is gone"
      result "$c" "Dismiss took the message away and did nothing else" pass
      gui_quit
      ;;
    panel)
      start; change; swap_for_a_folder
      resize 640
      gui_wait_until "the Map has gone from the narrow window" bash -c "! python3 -I '$GUI_DIR/atspi_probe.py' omriss | grep -qF -- \"[landmark] 'Document Map'\""
      gui_focus_node entry 'Edit section text'
      gui_key F9; gui_wait_until "the panel is open" panel_open
      gui_key ctrl+s; gui_wait_until "the question about the changed file" gui_tree_has "[button] 'Overwrite'"
      gui_press button Overwrite
      gui_wait_until "the message that the save failed" said
      panel_open || fail "$c" "the panel stays open while the message arrives" "it closed"
      within "Writing Area" "button" "Dismiss" box >/dev/null || fail "$c" "the message is in the tree while the panel is open" "none"
      announced "$SAID" || fail "$c" "the message is announced while the panel is open" "$(python3 -W ignore -I "$GUI_DIR/atspi_live.py" omriss | head -3)"
      result "$c" "a message that arrives with the panel open is in the tree and announced" pass
      # RFC-080 section 15.10: it is never covered. The panel starts where the message ends, so that its words and buttons are whole and can be
      # pressed with the pointer while the panel is open; the panel's own Close is whole too.
      read -r _ py _ _ <<<"$(box landmark 'Document Map')" || fail "$c" "the panel has a box" "none"
      read -r dx dy dw dh <<<"$(within "Writing Area" button Dismiss box)" || fail "$c" "the message's Dismiss has a box" "none"
      [ $((dy + dh)) -le $((py + 2)) ] || fail "$c" "the panel starts below the message (it is not covered)" "Dismiss ends at $((dy + dh)), the panel starts at $py"
      read -r _ cy _ _ <<<"$(box button 'Close')" || fail "$c" "the panel's Close has a box" "none"
      [ "$cy" -ge "$py" ] || fail "$c" "the panel's Close is in the panel" "Close at $cy, the panel starts at $py"
      result "$c" "the panel starts where the message ends (Dismiss ends at $((dy + dh)), the panel starts at $py): nothing covers it" pass
      # Tab from the panel reaches it.
      gui_key F9; gui_key F9; gui_wait_until "the panel is open again" panel_open
      reached=""
      for i in $(seq 40); do
        gui_key Tab; sleep 0.25
        if gui_focused_is button 'Dismiss'; then reached=$i; break; fi
      done
      [ -n "$reached" ] || fail "$c" "Tab reaches the message's Dismiss from the panel" "not in 40 presses; on $(gui_focused | head -1)"
      result "$c" "Tab from the open panel reaches the message's Dismiss (press $reached)" pass
      # F6 reaches the Writing Area, and the message is the control before its field.
      reached=""
      for i in 1 2 3 4; do
        gui_key F6; sleep 0.4
        if gui_focused_is entry 'Edit section text'; then reached=$i; break; fi
      done
      [ -n "$reached" ] || fail "$c" "F6 reaches the Writing Area with the panel open" "on $(gui_focused | head -1)"
      gui_key shift+Tab; sleep 0.4
      gui_focused_is button 'Dismiss' || fail "$c" "Shift+Tab from the field reaches the message" "on $(gui_focused | head -1)"
      panel_open || fail "$c" "the panel stays open while the keyboard is in the Writing Area" "it closed"
      result "$c" "F6 reaches the Writing Area (press $reached), and the message is the control before its field" pass
      gui_shot "messages-panel"
      # And the pointer reaches it while the panel is open (a press outside the panel closes the panel, as it did).
      click_box "$(within "Writing Area" button Dismiss box)" || fail "$c" "press the message's Dismiss with the panel open" "no box"
      gui_wait_until "the message is gone" bash -c "! python3 -I '$GUI_DIR/atspi_probe.py' omriss | grep -qF -- '$SAID'"
      result "$c" "Dismiss, pressed with the pointer while the panel was open, took the message away" pass
      gui_quit
      ;;
    order)
      printf 'this is not toml {{{' > "$SETTINGS"
      start
      gui_wait_until "the settings notice" gui_tree_has "Your settings file"
      gui_focus_node entry 'Edit section text'
      gui_key_retry 3 ctrl+Home; gui_key_retry 3 ctrl+a
      gui__xtype "$GUI_X_WINDOW" '```'; sleep 0.5   # an unclosed fence: the next heading is text now
      gui_key F6; sleep 1
      gui_wait_until "the structure notice" gui_tree_has "altered this document"
      swap_for_a_folder; save_and_overwrite
      # Where each kind is, on the screen and in the tree, by its words (the rows say nothing of themselves: they are not live, and have no
      # role). The announcer holds the same words out of sight; it is not a place.
      read -r _ ay _ _ ao <<<"$(where "$SAID")" || fail "$c" "the failed save is in the Writing Area" "none"
      read -r _ by _ _ bo <<<"$(where "altered this document")" || fail "$c" "the structure notice is in the Writing Area" "none"
      read -r _ ny _ _ no <<<"$(where "Your settings file")" || fail "$c" "the settings notice is in the Writing Area" "none"
      [ "$ay" -lt "$by" ] && [ "$by" -lt "$ny" ] \
        || fail "$c" "newest first on the screen: the failed save, the structure notice, the settings notice" "y = $ay, $by, $ny"
      [ "$ao" -lt "$bo" ] && [ "$bo" -lt "$no" ] \
        || fail "$c" "newest first in the tree, the order a screen reader reads and Tab goes in" "places $ao, $bo, $no"
      result "$c" "three kinds at once stand newest first (y $ay < $by < $ny; tree places $ao < $bo < $no)" pass
      gui_shot "messages-order"
      gui_quit
      ;;
    *) gui_abort "no such case: $c" ;;
  esac
done
echo "regress-messages: done"
