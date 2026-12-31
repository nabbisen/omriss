#!/usr/bin/env bash
# RFC-080 section 15.10 (PR 3b), Linux: what each kind of waiting message sends to an assistive technology (AT-SPI, through
# WebKitGTK), when it arrives and when the view changes while it stands. Measures; asserts nothing by itself (regress-announce.sh does).
#
#     bash scripts/gui/measure-announce.sh [failed|unconfirmed|structure|settings]...      (all four by default)
#
#   failed       a save that cannot be made (the file is replaced by a folder): the message arrives.
#   unconfirmed  a save the disk did not confirm: needs the scratch build of `build-announce.sh` (OMRISS_SCRATCH_UNCONFIRMED).
#   structure    the structure notice (an unclosed fence typed into the field, then F6).
#   settings     a settings notice (a damaged settings.toml) at the start.
#
# Each case has two phases: `arrive` (from just before the message is made, 7 s) and `views` (the view changes while the message
# stands: Up to the overview, Back to the section). The events are those of `atspi_events.py`, one file per phase in
# $OMRISS_GUI_WORK/announce/ (lines: seconds, event type, role, name, live attribute, detail1, text). Printed: a count per kind of event
# for the message's own nodes and for the whole page.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(failed unconfirmed structure settings)
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this measurement needs the private session (its own display and accessibility bus)"
W="$OMRISS_GUI_WORK/announce"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
TWO=$'# One\n\nfirst\n\n# Two\n\nsecond\n'
SECONDS_ARRIVE=${SECONDS_ARRIVE:-7}
SECONDS_VIEWS=${SECONDS_VIEWS:-9}

trap 'gui__cleanup' EXIT
fresh() { rm -rf "$doc"; printf '%s' "$TWO" > "$doc"; rm -rf "$W/other"; mkdir -p "$W/other"; rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"; }
start() { gui_launch "$doc" >/dev/null; gui_wait_until "the page is there" gui_tree_has "[button] 'Save"; sleep 1; }

# listen FILE SECONDS: the listener runs in the background; returns when it says it listens.
LISTENER=""
listen() {
  python3 -W ignore -I "$GUI_DIR/atspi_events.py" "$2" > "$1" 2>&1 &
  LISTENER=$!
  local i; for i in $(seq 50); do grep -q '^listening' "$1" 2>/dev/null && return 0; sleep 0.2; done
  gui_abort "the event listener did not start"
}
stop_listening() { wait "$LISTENER" 2>/dev/null; LISTENER=""; }

# summary FILE: how many events of each kind, the message's own and the page's. A message's node is one that is a live region, an alert
# or a status, or whose name is the message's words.
summary() {
  local f=$1
  printf '  %-22s %s events in all\n' "$(basename "$f" .txt)" "$(grep -c ' object:' "$f")"
  grep ' object:' "$f" | grep -v 'state-changed:focused\|text-caret-moved\|property-change' \
    | sed -E 's/^ *[0-9.]+s //; s/ detail1=.*//' | sed -E "s/'[^']{40,}'/'...'/" | sort | uniq -c | sort -rn | head -14 | sed 's/^/      /'
}

make_message() { # CASE: what makes the message arrive (the listener already runs)
  case "$1" in
    failed|unconfirmed)
      if [ "$1" = failed ]; then
        rm -f "$doc"; mkdir "$doc"; printf 'x' > "$doc/x"
        gui_key ctrl+s; gui_wait_until "the question about the changed file" gui_tree_has "[button] 'Overwrite'"
        gui_press button Overwrite
      else
        gui_key ctrl+s
      fi ;;
    structure)
      gui_focus_node entry 'Edit section text'
      gui_key_retry 3 ctrl+Home
      gui__xtype "$GUI_X_WINDOW" '```'; gui_key Return; sleep 0.5
      gui_key F6 ;;
  esac
}

for c in "${cases[@]}"; do
  fresh
  case "$c" in
    unconfirmed) export OMRISS_SCRATCH_UNCONFIRMED=1 ;;
    *) unset OMRISS_SCRATCH_UNCONFIRMED ;;
  esac
  echo "== $c"
  if [ "$c" = settings ]; then
    printf 'this is not toml {{{' > "$SETTINGS"
    listen "$W/$c-arrive.txt" "$SECONDS_ARRIVE"
    start
    sleep 3
    stop_listening
  else
    start
    case "$c" in failed|unconfirmed) gui_type_into entry 'Edit section text' "typed here " ;; esac
    listen "$W/$c-arrive.txt" "$SECONDS_ARRIVE"
    make_message "$c"
    sleep 4
    stop_listening
  fi
  summary "$W/$c-arrive.txt"
  gui_wait_until "the message stands" bash -c "python3 -I '$GUI_DIR/atspi_probe.py' omriss | grep -qE 'live=assertive|container-live|xml-roles=alert|status bar'"
  listen "$W/$c-views.txt" "$SECONDS_VIEWS"
  gui_press button 'Up'; sleep 2
  gui_press button 'Back'; sleep 2
  sleep 2
  stop_listening
  summary "$W/$c-views.txt"
  gui_shot "announce-$c"
  gui_quit
done
echo "measure-announce: done; the events are in $W"
