#!/usr/bin/env bash
# Task 032: omriss died of SIGSEGV once, inside GTK's event dispatch, while the harness typed. How often, and what makes it happen?
# A measurement: it counts, and judges nothing.
#
#     bash scripts/gui/measure-launch-crash.sh RUNS [typed|clients|held]
#
# RUNS launches, each the way scripts/gui/measure-wide-page.sh does them (en, 125 %, Wrap on, a file with one long line): launch,
# wait for the editor, focus it, Ctrl+End, Up, End, type twenty letters, quit.
#   typed    only that.                                                          (the rate of the harness as it is)
#   held     the same as clients, with one more accessibility client started before the editor is touched and kept until the run
#            ends (atspi_hold.py, the one the harness holds for every run since task 033), so that the application is never left
#            without one. (is it the LAST client going away?)
#   clients  the same, and while the letters are typed, short-lived accessibility clients (the harness's own read, atspi_text.py)
#            start and exit one after the other, as they do between the harness's steps. (is it the clients going away?)
# Each launch is one line: "RUN n: ok" or "RUN n: crashed (...)", and the end prints the count. The system's coredump record of
# this run's processes (RFC-087 section 10) decides "crashed", not the script's own opinion.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

runs=${1:-50}; mode=${2:-typed}
case "$mode" in typed|clients|held) ;; *) gui_abort "mode: typed, clients or held" ;; esac
# The harness holds one accessibility client for a whole run now (task 033); this script is the reproduction of the crash that holding one
# prevents, so it asks for none: `held` starts its own, `typed` and `clients` run with no client at all between the readers.
export OMRISS_GUI_HOLD_CLIENT=0
gui_init
W="$OMRISS_GUI_WORK/launch-crash"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
rm -rf "$W"; mkdir -p "$W"
trap 'gui__cleanup' EXIT
words='lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore. '
line=""; for _ in $(seq 1 55); do line+="$words"; done
printf '# Wide\n\n%s\n' "$line" > "$W/wide.md"
field='Edit section text'

# The number of this run's processes that have dumped core so far.
dumps() { gui__core_dumps 2>/dev/null | grep -c . || true; }

crashed=0; failed=0
for n in $(seq 1 "$runs"); do
  rm -rf "$CONF"; mkdir -p "$CONF"
  printf 'language = "en"\ntext_size = 125\nline_wrap = true\n' > "$CONF/settings.toml"
  before=$(dumps)
  (
    gui_launch "$W/wide.md"
    if [ "$mode" = held ]; then
      python3 -I "$GUI_DIR/atspi_hold.py" >/dev/null 2>&1 &
      holder=$!; echo "$holder" > "$W/holder.pid"
      sleep 2
    fi
    gui_wait_until "the editor is there" gui_tree_has "[entry] '$field"
    gui_focus_node entry "$field"; sleep 0.3
    gui_key_retry 3 ctrl+End
    gui_key Up; gui_key End
    if [ "$mode" = clients ] || [ "$mode" = held ]; then
      ( for _ in $(seq 1 12); do python3 -I "$GUI_DIR/atspi_text.py" omriss frame '' >/dev/null 2>&1; done ) &
      cl=$!
    fi
    gui__xtype "$GUI_X_WINDOW" "xxxxxxxxxxxxxxxxxxxx"
    [ "$mode" = typed ] || wait "$cl"
    sleep 1
    [ "$mode" != held ] || kill "$holder" 2>/dev/null
    gui_quit
  ) >"$W/run-$n.log" 2>&1
  rc=$?
  # Whatever way the run ended, no holder outlives it (the next application must start with no client at all).
  if [ -f "$W/holder.pid" ]; then kill "$(cat "$W/holder.pid")" 2>/dev/null; rm -f "$W/holder.pid"; fi
  after=$(dumps)
  if [ "$after" -gt "$before" ]; then
    crashed=$((crashed + 1)); echo "RUN $n: crashed (rc $rc; $(gui__core_dumps 2>/dev/null | tail -1))"
  elif [ "$rc" -ne 0 ]; then
    failed=$((failed + 1)); echo "RUN $n: the harness failed, no core dump (rc $rc): $(tail -1 "$W/run-$n.log" | cut -c1-150)"
    gui__stop_ours
  else
    echo "RUN $n: ok"
  fi
done
echo "RESULT mode=$mode runs=$runs crashed=$crashed harness_failed=$failed build=${OMRISS_BIN:-default}"
