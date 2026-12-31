#!/usr/bin/env bash
# RFC-080 section 15.10 (PR 3b), Linux: what each kind of waiting message sends to an assistive technology (AT-SPI, through
# WebKitGTK), when it arrives and when the view changes while it stands: measured, and the rules that follow from the measurement.
#
#     bash scripts/gui/regress-announce.sh [failed|structure|settings|unconfirmed]...      (the first three by default)
#
#   failed       a save that cannot be made (the file is replaced by a folder): the message arrives.
#   structure    the structure notice (an unclosed fence typed at the start of the field, then F6).
#   settings     a settings notice (a damaged settings.toml) at the start; only the view changes are asked of it (it has arrived when the
#                page is first drawn, before a client can listen).
#   unconfirmed  a save the disk did not confirm: needs the scratch build whose save says so (OMRISS_SCRATCH_UNCONFIRMED); not by default.
#
# Each case has two phases: `arrive` (from just before the message is made) and `views` (the view changes while the message stands: Up to
# the overview, Back to the section). The events are those of `atspi_events.py`, one file per phase in $OMRISS_GUI_WORK/announce/.
#
# What was measured (WebKitGTK 2.54, GTK 3, AT-SPI 2.62, with Orca 51.2's own rules read from its source):
#   * No form of live text sends `object:text-changed:insert` or `object:announcement` from a live region (11 forms tried by
#     `measure-live-forms.sh`: an element inserted already filled, with aria-live or role=alert; text put into an empty live region; a text
#     node's data changed; children replaced; `IsAriaLiveRegionManagement` on). Orca presents a live message only on those two.
#     The engine's only event is `object:children-changed:add` from the live container, for the element added to it. So nothing the
#     application can write is announced by this engine today; the rules below are the ones that make the page announce when the engine does.
#   * A live element that is inserted with the pane (today's rows) sends the same add event again each time the view changes: 2 to 4 per change.
#
# The rules checked (RESULT lines):
#   standing  before any message the page has its assertive and its polite live region, empty (the announcer: always there, whatever the view);
#   arrive    the arrival is one `children-changed:add` from a live container, of one element that is not a button (the words), and the
#             words are in the live region that was there: assertive for a failed save, polite for the structure notice;
#   views     no `children-changed` from any live container when the view changes (the region of rows comes and goes; nothing is live in it).
# Red on a build before PR 3b: `standing` (no empty assertive region), `arrive` (the buttons of the live row are added, 2), `views` (2 to 4).
# Prints a RESULT line per rule; a rule that fails is a finding (the run goes on, and ends red).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(failed structure settings)
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this measurement needs the private session (its own display and accessibility bus)"
W="$OMRISS_GUI_WORK/announce"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
TWO=$'# One\n\nfirst\n\n# Two\n\nsecond\n'
red=0

trap 'gui__cleanup' EXIT
result() { printf 'RESULT %-12s %-92s %s\n' "$1" "$2" "$3"; }
check() { # CASE WHAT CONDITION-COMMAND...: a rule
  local c=$1 what=$2; shift 2
  if "$@"; then result "$c" "$what" pass; else result "$c" "$what" "FAIL"; red=1; fi
}
fresh() { rm -rf "$doc"; printf '%s' "$TWO" > "$doc"; rm -rf "$W/other"; mkdir -p "$W/other"; rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"; }
start() { gui_launch "$doc" >/dev/null; gui_wait_until "the page is there" gui_tree_has "[button] 'Save"; sleep 1; }

LISTENER=""
listen() { # FILE SECONDS: the listener runs in the background; returns when it says it listens.
  python3 -W ignore -I "$GUI_DIR/atspi_events.py" "$2" > "$1" 2>&1 &
  LISTENER=$!
  local i; for i in $(seq 50); do grep -q '^listening' "$1" 2>/dev/null && return 0; sleep 0.2; done
  gui_abort "the event listener did not start"
}
stop_listening() { wait "$LISTENER" 2>/dev/null; LISTENER=""; }

live() { python3 -W ignore -I "$GUI_DIR/atspi_live.py" omriss; }
live_words() { live | grep -F -- "live=$1 " | sed -E "s/^live=[a-z]+ role=[^ ]+( [^ ]+)* words=//" | tr '\n' ' '; }  # what the regions of that politeness hold
# The announcer's regions, as the tree has them: an assertive one (the alert) and a polite one (the status), both there before any message.
has_empty_region() { live | grep -E -- "^live=$1 role=[^ ]+( [^ ]+)* words=''$" >/dev/null; }

# live_adds FILE: how many `children-changed:add` events came from a live container; and of them, how many added a button.
live_adds() { grep ' object:children-changed:add ' "$1" | grep -c ' live='; }
live_changes() { grep ' object:children-changed:' "$1" | grep -c ' live='; }
live_button_adds() { grep ' object:children-changed:add ' "$1" | grep ' live=' | grep -c "data=\"<button"; }

summary() { # FILE: how many events of each kind (the page's own noise left out)
  local f=$1
  printf '  %-20s %s events in all\n' "$(basename "$f" .txt)" "$(grep -c ' object:' "$f")"
  grep ' object:' "$f" | grep -v 'state-changed:focused\|text-caret-moved\|property-change\|(error:' \
    | sed -E 's/^ *[0-9.]+s //; s/ detail1=.*//' | sed -E "s/'[^']{40,}'/'...'/" | sort | uniq -c | sort -rn | head -8 | sed 's/^/      /'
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
words_of() { case "$1" in failed) echo "save here" ;; unconfirmed) echo "did not confirm" ;; structure) echo "altered this document" ;; settings) echo "Your settings file" ;; esac; }
politeness_of() { case "$1" in structure) echo polite ;; *) echo assertive ;; esac; }

for c in "${cases[@]}"; do
  fresh
  case "$c" in
    unconfirmed) export OMRISS_SCRATCH_UNCONFIRMED=1 ;;
    *) unset OMRISS_SCRATCH_UNCONFIRMED ;;
  esac
  echo "== $c"
  p=$(politeness_of "$c"); said=$(words_of "$c")
  if [ "$c" = settings ]; then
    printf 'this is not toml {{{' > "$SETTINGS"
    start
    # It arrived with the first drawing: the announcer holds its words (they stay ten seconds), and the region of rows holds the notice.
    gui_wait_until "the settings notice" gui_tree_has "Your settings file"
    check "$c" "the announcer says the notice (an assertive region holds its words)" bash -c "python3 -W ignore -I '$GUI_DIR/atspi_live.py' omriss | grep -F -- 'live=assertive ' | grep -qF -- '$said'"
  else
    start
    case "$c" in failed|unconfirmed) gui_type_into entry 'Edit section text' "typed here " ;; esac
    check "$c" "standing: the page has its $p region, empty, before any message" has_empty_region "$p"
    listen "$W/$c-arrive.txt" 8
    make_message "$c"
    sleep 1.5
    got=$(live_words "$p")
    sleep 3
    stop_listening
    summary "$W/$c-arrive.txt"
    case "$got" in *"$said"*) ok=0 ;; *) ok=1 ;; esac
    check "$c" "arrive: the $p region that was there holds the message's words" test "$ok" = 0
    n=$(live_adds "$W/$c-arrive.txt")
    check "$c" "arrive: one element is added to a live container ($n)" test "$n" = 1
    check "$c" "arrive: and it is not a button ($(live_button_adds "$W/$c-arrive.txt") of the adds are)" test "$(live_button_adds "$W/$c-arrive.txt")" = 0
  fi
  gui_wait_until "the message stands" gui_tree_has "[button] 'Dismiss"
  listen "$W/$c-views.txt" 9
  gui_press button 'Up'; sleep 2
  gui_press button 'Back'; sleep 2
  sleep 2
  stop_listening
  summary "$W/$c-views.txt"
  check "$c" "views: nothing is sent by a live container when the view changes twice ($(live_changes "$W/$c-views.txt"))" test "$(live_changes "$W/$c-views.txt")" = 0
  gui_shot "announce-$c"
  gui_quit
done
echo "regress-announce: done; the events are in $W"
exit $red
