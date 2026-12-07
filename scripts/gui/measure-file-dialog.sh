#!/usr/bin/env bash
# RFC-089 §9.2.3: what the user sees when the file dialog can and cannot open, on Linux, with rfd 0.18.
# One case per run (a private session each, so nothing of the desktop's portal is touched):
#
#     bash scripts/gui/measure-file-dialog.sh portal                  the portal's chooser (GTK's, in the private session)
#     bash scripts/gui/measure-file-dialog.sh no-portal-zenity-cancel no portal; a `zenity` that is cancelled (exit 1)
#     bash scripts/gui/measure-file-dialog.sh no-portal-zenity-picks  no portal; a `zenity` that prints a path
#     bash scripts/gui/measure-file-dialog.sh no-portal-no-zenity     no portal and no `zenity` at all
#
# The `zenity` of the two middle cases is a stand-in script: zenity is not installed on the machine this was
# measured on, and a run installs nothing. It shows what rfd does with zenity's exit status and output, not
# zenity's own window. In every case, for Open and then for Save As, it prints what happened (RESULT lines):
# whether a window appeared, what the application's window title and status line say afterwards.
set -uo pipefail
case_name=${1:?portal, no-portal-zenity-cancel, no-portal-zenity-picks or no-portal-no-zenity}
case "$case_name" in
  portal) ;;
  no-portal-*) export OMRISS_GUI_PORTAL=none ;;
  *) echo "unknown case: $case_name" >&2; exit 2 ;;
esac
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gui_init
W="$OMRISS_GUI_WORK/dialog-$case_name"
rm -rf "$W"; mkdir -p "$W/bin"
printf '# Dialog\n\nSome words.\n' > "$W/start.md"
printf '# Chosen\n\nThe file the dialog picked.\n' > "$W/chosen.md"

case "$case_name" in
  no-portal-zenity-cancel) printf '#!/bin/sh\nexit 1\n' > "$W/bin/zenity"; chmod +x "$W/bin/zenity"; export PATH="$W/bin:$PATH" ;;
  no-portal-zenity-picks) printf '#!/bin/sh\necho "%s"\nexit 0\n' "$W/chosen.md" > "$W/bin/zenity"; chmod +x "$W/bin/zenity"; export PATH="$W/bin:$PATH" ;;
  no-portal-no-zenity) command -v zenity >/dev/null 2>&1 && gui_abort "zenity is on this PATH; this case needs none" ;;
esac

# The status bar's message: the text of the first node after the status bar's landmark (any language).
status_line() {
  gui_tree | awk '/xml-roles=contentinfo/ {f=1; next} f && /text=/ {print; exit}' \
    | sed -E "s/^.*text=[\"']//; s/[\"']\$//" | cut -c1-260 || true
}
a_window_appeared() { gui__chooser_window >/dev/null 2>&1; }
cancel_chooser() { # focus the chooser, then Escape, as a person would
  local c; c=$(gui__chooser_window) || return 0
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus --sync "$c" 2>/dev/null; sleep 0.5
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool key Escape
}
cancel_chooser() { # focus the chooser, then Escape, as a person would
  local c; c=$(gui__chooser_window) || return 0
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus --sync "$c" 2>/dev/null; sleep 0.5
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool key Escape
}
see() { # LABEL
  local t; t=$(gui_window_title)
  printf 'RESULT %-18s window title "%s"; chooser window: %s; status: %s\n' "$1" "$t" "$(a_window_appeared && echo yes || echo no)" "$(status_line)"
}

gui_launch "$W/start.md"
see "before"
# --- Open
gui_key ctrl+o
sleep 4
see "Open, after 4 s"
if a_window_appeared; then
  printf 'RESULT %-18s a chooser window is up; Escape (Cancel)\n' "Open"
  cancel_chooser; sleep 2
  see "Open, cancelled"
  gui_key ctrl+o
  gui_choose_file "$W/chosen.md" "chosen.md"
  see "Open, chosen"
fi
gui_shot "dialog-$case_name-open"
# --- Save As
SAVE_AS=${OMRISS_GUI_SAVE_AS:-Save As}   # the button's name in the language of the run
gui_wait_until "the Save As button is in the tree" gui_tree_has "[button] '$SAVE_AS"
# The press can time out: the dialog is shown on the application's own thread, so the application does not answer while it is up.
python3 -W ignore -I "$GUI_DIR/atspi_act.py" omriss button "$SAVE_AS" >/dev/null 2>&1 || true
sleep 4
see "Save As, after 4 s"
if a_window_appeared; then
  printf 'RESULT %-18s a chooser window is up; Escape (Cancel)\n' "Save As"
  cancel_chooser; sleep 2
  see "Save As, cancelled"
fi
gui_shot "dialog-$case_name-saveas"
gui_quit
