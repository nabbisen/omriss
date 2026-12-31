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
# RFC-080 section 15.12 (PR 3d) adds the cases where the window cannot be heard in. Orca presents an announcement only from the ACTIVE application, so a
# message that arrives while another window is active is said once, when omriss next becomes active, if it still stands:
#   away       (not in the default run) a settings notice at start-up, another window being the active one. It cannot be arranged here: the private
#              session has no window manager, and GTK takes the focus for a window as it maps, so the notice always arrives in an active window.
#              The start-up case is covered at Level 2 (a message there when the page is first drawn, the window not yet active).
#   inactive   a failed save that arrives while another window is active (pressed through AT-SPI, which needs no focus): the same;
#   ja         the failed save once in Japanese (the interface language): the words reach Orca's speech in Japanese.
# Red on PR 3c: it raises the announcement at once, to an application Orca is not listening to, and never again (`away` and `inactive` read 0 on activation).
# If a later WebKitGTK starts to say a live region's text, the page's announcer and the window would both speak: `arrive` then reads two, and fails.
# Red on a build before PR 3c: Orca says nothing of the message (`arrive`: 0 lines, 0 announcements).
#
# Prints a RESULT line per rule; a rule that fails is a finding (the run goes on, and ends red). Ends with the proof of silence (SILENT proven).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
. "$(dirname "${BASH_SOURCE[0]}")/silent-orca.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(failed structure settings inactive ja)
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

trap 'kill ${LISTENER:+"$LISTENER"} 2>/dev/null; other_stop; silent_orca_stop; silent_report; gui__cleanup' EXIT
result() { printf 'RESULT %-12s %-96s %s\n' "$1" "$2" "$3"; }
check() { local c=$1 what=$2; shift 2; if "$@"; then result "$c" "$what" pass; else result "$c" "$what" "FAIL"; red=1; fi; }
fresh() { rm -rf "$doc"; printf '%s' "$TWO" > "$doc"; rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$SETTINGS"; }
start() { # [LABEL]: the window is the focused one (Orca presents only what the active application says)
  gui_launch "$doc" >/dev/null; gui_wait_until "the page is there" gui_tree_has "[button] '${1:-Save}"; sleep 1; gui_require_input
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$GUI_X_WINDOW"; sleep 1; }
start_away() { # [LABEL]: the window is up, and NOT the focused one: another window is
  gui_launch "$doc" >/dev/null; gui_require_input; gui_wait_until "the page is there" gui_tree_has "[button] '${1:-Save}"; sleep 1
  focus_other; sleep 1; }

OTHER=""
other_start() { env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY="$OMRISS_GUI_DISPLAY" python3 -W ignore "$GUI_DIR/announce-probe.py" 100000000 1000 > "$W/other.log" 2>&1 &
  OTHER=$!; gui_wait_until "the other window" grep -q '^probe-ready' "$W/other.log"; sleep 1; }
other_stop() { [ -z "$OTHER" ] || { kill "$OTHER" 2>/dev/null; wait "$OTHER" 2>/dev/null; }; OTHER=""; }
focus_other() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --name 'Announce probe' | head -1)"; }
focus_omriss() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus "$GUI_X_WINDOW"; }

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
words_of() { case "$1" in ja) echo "保存できませんでした" ;; away) echo "Your settings file" ;; inactive) echo "save here" ;; failed) echo "save here" ;; unconfirmed) echo "did not confirm" ;; structure) echo "altered this document" ;; settings) echo "Your settings file" ;; esac; }
level_of() { case "$1" in structure) echo 1 ;; *) echo 2 ;; esac; }

# The cases where the window cannot be heard in (RFC-080 section 15.12).
away_case() { # away | inactive
  local c=$1 said; said=$(words_of "$c")
  other_start
  if [ "$c" = away ]; then
    printf 'this is not toml {{{' > "$SETTINGS"
    listen "$W/$c-arrive.txt" 24
    start_away
    gui_wait_until "the settings notice" gui_tree_has "Your settings file"
  else
    start; gui_focus_node entry 'Edit section text'; gui__xtype "$GUI_X_WINDOW" "typed here "; sleep 1
    focus_other; sleep 1
    listen "$W/$c-arrive.txt" 24
    rm -f "$doc"; mkdir "$doc"; printf 'x' > "$doc/x"
    gui_press button Save; gui_wait_until "the question about the changed file" gui_tree_has "[button] 'Overwrite'"
    gui_press button Overwrite
    gui_wait_until "the message" gui_tree_has "save here"
  fi
  sleep 4
  check "$c" "inactive: another window is active, so nothing is raised ($(announcements "$W/$c-arrive.txt" "$said") announcement(s))" test "$(announcements "$W/$c-arrive.txt" "$said")" = 0
  check "$c" "inactive: and nothing is said ($(said_count "$said") line(s))" test "$(said_count "$said")" = 0
  focus_omriss; sleep 4
  stop_listening
  check "$c" "activated: Orca said the words once ($(said_count "$said") line(s) of its speech)" test "$(said_count "$said")" = 1
  check "$c" "activated: one object:announcement carried them ($(announcements "$W/$c-arrive.txt" "$said"))" test "$(announcements "$W/$c-arrive.txt" "$said")" = 1
  check "$c" "activated: assertive (detail1=$(politeness "$W/$c-arrive.txt" "$said"))" test "$(politeness "$W/$c-arrive.txt" "$said")" = 2
  # Away and back: it was said, so it is not said again.
  listen "$W/$c-back.txt" 10
  focus_other; sleep 2; focus_omriss; sleep 3
  stop_listening
  check "$c" "again: leaving and coming back says nothing more ($(said_count "$said") line(s), $(grep -c ' object:announcement ' "$W/$c-back.txt") announcement(s))" bash -c "test $(said_count "$said") = 1 && test $(grep -c ' object:announcement ' "$W/$c-back.txt") = 0"
  cp "$OMRISS_SPOKEN_LOG" "$W/$c-spoken.txt"
  other_stop
  gui_quit
}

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
    away|inactive) echo "== $c"; away_case "$c"; continue ;;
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
