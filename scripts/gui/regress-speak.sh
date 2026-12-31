#!/usr/bin/env bash
# RFC-080 section 15.11 (PR 3c), Linux: a message that waits is SPOKEN, once, when it arrives, and not again when the view changes; measured with a real
# Orca whose speech goes to a file (silent-orca.sh), never to a speaker.
#
#     bash scripts/gui/regress-speak.sh [failed|structure|settings|unconfirmed]...      (the first three by default)
#
# The page's own announcer is silent on this engine (RFC-080 section 15.10), so the words Orca says come from the window's own accessible object
# (`shell/speak.rs`: ATK's `notification`, which at-spi2-atk sends as `object:announcement`). Per case:
#   standing   before the message Orca has not said its words;
#   arrive     Orca said the words ONCE (the stack's spoken.log holds them in one line), and the bus carried ONE `object:announcement` from omriss, of the
#              right politeness (assertive for a failed or unconfirmed save and a settings notice, polite for the structure notice);
#   views      after the view changed twice (Up, Back) the words were still said once, and no further announcement came.
# RFC-080 section 15.11 (PR 3c) also has `ja`: the failed save once in Japanese (the interface language): the words reach Orca's speech in Japanese.
# (Orca 51.2 says an announcement from any application, active or not: measured with `OTHER_ACTIVE=1 measure-shell-announce.sh`, RFC-080 section 15.13;
# so there is no case for a window that is not the active one.)
# If a later WebKitGTK starts to say a live region's text, the page's announcer and the window would both speak: `arrive` then reads two, and fails.
# Red on a build before PR 3c: Orca says nothing of the message (`arrive`: 0 lines, 0 announcements).
#
# Prints a RESULT line per rule; a rule that fails is a finding (the run goes on, and ends red). Ends with the proof of silence (SILENT proven).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
. "$(dirname "${BASH_SOURCE[0]}")/silent-orca.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(failed structure settings ja)
silent_watch_start
gui_init
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this needs the private session (its own display, buses and speech)"
silent_speech_start
W="$OMRISS_GUI_WORK/speak"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
TWO=$'# One\n\nfirst\n\n# Two\n\nsecond\n'
red=0

trap 'kill ${LISTENER:+"$LISTENER"} 2>/dev/null; silent_orca_stop; silent_report; gui__cleanup' EXIT
result() { printf 'RESULT %-12s %-96s %s\n' "$1" "$2" "$3"; }
check() { local c=$1 what=$2; shift 2; if "$@"; then result "$c" "$what" pass; else result "$c" "$what" "FAIL"; red=1; fi; }
fresh() { rm -rf "$doc"; printf '%s' "$TWO" > "$doc"; rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"; }
start() { # [LABEL]: the window is the focused one (Orca presents only what the active application says)
  gui_launch "$doc" >/dev/null; gui_wait_until "the page is there" gui_tree_has "[button] '${1:-Save}"; sleep 1; gui_require_input
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$GUI_X_WINDOW"; sleep 1; }

LISTENER=""
listen() { python3 -W ignore -I "$GUI_DIR/atspi_events.py" "$2" > "$1" 2>&1 &
  LISTENER=$!; local i; for i in $(seq 50); do grep -q '^listening' "$1" 2>/dev/null && return 0; sleep 0.2; done; gui_abort "the event listener did not start"; }
stop_listening() { wait "$LISTENER" 2>/dev/null; LISTENER=""; }

said_count() { grep -cF -- "$1" "$OMRISS_SPOKEN_LOG"; }          # lines of what Orca spoke that hold the words
announcements() { grep ' object:announcement ' "$1" | grep -cF -- "$2"; }   # events from omriss with the words
politeness() { grep ' object:announcement ' "$1" | grep -F -- "$2" | head -1 | sed -E 's/.*detail1=([0-9]+).*/\1/'; }

make_message() {
  case "$1" in
    failed|unconfirmed)
      if [ "$1" = failed ]; then
        rm -f "$doc"; mkdir "$doc"; printf 'x' > "$doc/x"
        gui_key ctrl+s; gui_wait_until "the question about the changed file" gui_tree_has "[button] 'Overwrite'"
        gui_press button Overwrite
      else gui_key ctrl+s; fi ;;
    structure)
      gui_focus_node entry 'Edit section text'
      gui_key_retry 3 ctrl+Home
      gui__xtype "$GUI_X_WINDOW" '```'; gui_key Return; sleep 0.5
      gui_key F6 ;;
  esac
}
words_of() { case "$1" in ja) echo "保存できませんでした" ;; failed) echo "save here" ;; unconfirmed) echo "did not confirm" ;; structure) echo "altered this document" ;; settings) echo "Your settings file" ;; esac; }
level_of() { case "$1" in structure) echo 1 ;; *) echo 2 ;; esac; }

# The failed save in Japanese.
ja_case() {
  local c=ja said; said=$(words_of ja)
  printf 'language = "ja"\n' > "$SETTINGS"
  start "保存"
  gui_type_into entry 'セクションテキストを編集' "typed here "
  listen "$W/$c-arrive.txt" 9
  rm -f "$doc"; mkdir "$doc"; printf 'x' > "$doc/x"
  gui_key ctrl+s; gui_wait_until "the question about the changed file" gui_tree_has "[button] '上書き'"
  gui_press button 上書き
  sleep 4
  stop_listening
  check "$c" "arrive: Orca said the Japanese words once ($(said_count "$said") line(s) of its speech)" test "$(said_count "$said")" = 1
  check "$c" "arrive: one object:announcement carried them ($(announcements "$W/$c-arrive.txt" "$said"))" test "$(announcements "$W/$c-arrive.txt" "$said")" = 1
  check "$c" "arrive: assertive (detail1=$(politeness "$W/$c-arrive.txt" "$said"))" test "$(politeness "$W/$c-arrive.txt" "$said")" = 2
  cp "$OMRISS_SPOKEN_LOG" "$W/$c-spoken.txt"
  gui_quit
}

silent_orca_start "$W/orca-debug.txt"
for c in "${cases[@]}"; do
  fresh
  : > "$OMRISS_SPOKEN_LOG"
  case "$c" in
    ja) echo "== $c"; ja_case; continue ;;
  esac
  case "$c" in unconfirmed) export OMRISS_SCRATCH_UNCONFIRMED=1 ;; *) unset OMRISS_SCRATCH_UNCONFIRMED ;; esac
  echo "== $c"
  said=$(words_of "$c"); level=$(level_of "$c")
  : > "$OMRISS_SPOKEN_LOG"
  if [ "$c" = settings ]; then
    printf 'this is not toml {{{' > "$SETTINGS"
    listen "$W/$c-arrive.txt" 14
    start
    gui_wait_until "the settings notice" gui_tree_has "Your settings file"; sleep 2
    stop_listening
  else
    start
    case "$c" in failed|unconfirmed) gui_type_into entry 'Edit section text' "typed here " ;; esac
    check "$c" "standing: Orca has not said the words before the message" test "$(said_count "$said")" = 0
    listen "$W/$c-arrive.txt" 9
    make_message "$c"
    sleep 4
    stop_listening
  fi
  n=$(said_count "$said"); a=$(announcements "$W/$c-arrive.txt" "$said")
  check "$c" "arrive: Orca said the words once ($n line(s) of its speech)" test "$n" = 1
  check "$c" "arrive: one object:announcement from omriss carried them ($a)" test "$a" = 1
  check "$c" "arrive: its politeness is $([ "$level" = 2 ] && echo assertive || echo polite) (detail1=$(politeness "$W/$c-arrive.txt" "$said"))" test "$(politeness "$W/$c-arrive.txt" "$said")" = "$level"
  gui_wait_until "the message stands" gui_tree_has "[button] 'Dismiss"
  listen "$W/$c-views.txt" 9
  gui_press button 'Up'; sleep 2
  gui_press button 'Back'; sleep 2; sleep 2
  stop_listening
  check "$c" "views: after Up and Back Orca still said the words once ($(said_count "$said") line(s))" test "$(said_count "$said")" = "$n"
  check "$c" "views: no announcement came with the view changes ($(grep -c ' object:announcement ' "$W/$c-views.txt"))" test "$(grep -c ' object:announcement ' "$W/$c-views.txt")" = 0
  cp "$OMRISS_SPOKEN_LOG" "$W/$c-spoken.txt"
  gui_shot "speak-$c"
  gui_quit
done
echo "regress-speak: done; what Orca said, per case, is in $W/*-spoken.txt"
exit $red
