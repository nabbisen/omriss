# shellcheck shell=bash
# omriss GUI test harness. Source it from a scenario script:
#
#     . scripts/gui/lib.sh
#     gui_init
#     gui_launch "$OMRISS_GUI_WORK/copy.md"
#     gui_press button 'Abstract'
#     gui_wait_until "Abstract is the focused section" gui_tree_has "[heading] 'Abstract'"
#     gui_quit
#
# It implements the "GUI Evidence and Automation Rules" in
# .git-exclude/rules/project-instructions-gui-common.md, so a scenario gets them
# by default rather than by remembering them. scripts/gui/README.md explains
# each function and lists the prerequisites.
#
# By default a run is in a private session of its own (private.sh): the screen and the
# keyboard of the machine are not used. OMRISS_GUI_MODE=session runs it in the running
# niri session instead, as the harness did until RFC-090.
#
# Every function is prefixed `gui_`: an earlier copy of this file defined
# `tree`, which silently shadowed /usr/bin/tree in any script that sourced it.

GUI_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
GUI_REPO=$(cd "$GUI_DIR/../.." && pwd)

: "${OMRISS_BIN:=$GUI_REPO/target/release/omriss}"
: "${OMRISS_GUI_WORK:=$GUI_REPO/.git-exclude/tmp/gui}"
: "${OMRISS_GUI_EVIDENCE:=$OMRISS_GUI_WORK/evidence}"
: "${OMRISS_GUI_MODE:=private}"
# The session's X server in `session` mode. A private run sets its own (private.sh); a
# shell that a private run starts inherits it.
: "${OMRISS_GUI_DISPLAY:=:1}"
: "${OMRISS_GUI_LANG:=en_US.UTF-8}"
: "${OMRISS_GUI_TIMEOUT:=15}"
: "${OMRISS_GUI_THEME:=light}"

GUI_PID=""        # the omriss process this run launched
GUI_NIRI_ID=""    # its window, as niri knows it (session mode)
GUI_X_WINDOW=""   # its X11 window, for keyboard input (resolved on first use)

case "$OMRISS_GUI_MODE" in
  private|session) ;;
  *) echo "  ABORT: OMRISS_GUI_MODE must be 'private' or 'session', not '$OMRISS_GUI_MODE'" >&2; exit 1 ;;
esac
. "$GUI_DIR/private.sh"
gui__private() { [ "$OMRISS_GUI_MODE" = private ]; }

# ── reporting and failure ────────────────────────────────────────────────────

gui_log() { printf '  %s\n' "$*"; }

# Abort at the first anomaly (rule: "Assert, then continue"). Stops only the
# instance this run launched — never an omriss the user has open themselves.
gui_abort() {
  printf '  ABORT: %s\n' "$*" >&2
  gui__stop_ours
  exit 1
}

# gui_check DESC CMD [ARGS...] — run CMD; abort unless it succeeds.
gui_check() {
  local desc=$1; shift
  if "$@"; then gui_log "ok: $desc"; else gui_abort "check failed: $desc"; fi
}

# gui_wait_until DESC CMD [ARGS...] — poll CMD until it succeeds, or abort after
# OMRISS_GUI_TIMEOUT seconds. This replaces fixed `sleep`s: it waits exactly as
# long as the state takes to arrive, and fails loudly when it never does. It
# polls *state*; it never captures frames (rule: "No frame-sampling loops").
gui_wait_until() {
  local desc=$1; shift
  local deadline=$((SECONDS + OMRISS_GUI_TIMEOUT))
  until "$@"; do
    [ "$SECONDS" -lt "$deadline" ] || gui_abort "timed out after ${OMRISS_GUI_TIMEOUT}s waiting for: $desc"
    sleep 0.2
  done
}

# ── prerequisites ────────────────────────────────────────────────────────────

# Everything the harness needs, checked up front and named when missing. A
# dependency nobody wrote down surfaces as a confusing failure halfway through
# a run; this makes it surface as a sentence before anything starts.
gui_require() {
  local missing=()
  if gui__private; then
    gui__private_require
  else
    command -v niri >/dev/null 2>&1 || missing+=("niri — window ids, focus checks, screenshots")
    [ -S "/tmp/.X11-unix/X${OMRISS_GUI_DISPLAY#:}" ] \
      || missing+=("an X server on $OMRISS_GUI_DISPLAY — the app runs under XWayland so input reaches it")
  fi
  python3 -I -c 'import gi; gi.require_version("Atspi", "2.0"); from gi.repository import Atspi' \
    >/dev/null 2>&1 || missing+=("python3 with gi and Atspi 2.0 — python-gobject, at-spi2-core")
  # A Flatpak run (regress-flatpak.sh) runs the installed application, not this binary.
  [ "${OMRISS_GUI_FLATPAK:-}" = 1 ] || [ -x "$OMRISS_BIN" ] || missing+=("the binary $OMRISS_BIN — cargo build --release -p omriss")
  if [ ${#missing[@]} -ne 0 ]; then
    printf '  ABORT: missing prerequisites:\n' >&2
    printf '    - %s\n' "${missing[@]}" >&2
    exit 1
  fi
  # pgrep -x and the one-instance checks match the process by this exact name.
  [ "${OMRISS_GUI_FLATPAK:-}" = 1 ] || [ "$(basename "$OMRISS_BIN")" = omriss ] \
    || gui_abort "the binary under test must be named 'omriss', not '$(basename "$OMRISS_BIN")'"
}

# Keyboard and text input need xdotool on top of gui_require. Kept separate so
# the accessibility-only helpers work on a machine without it.
gui_require_input() {
  command -v xdotool >/dev/null 2>&1 \
    || gui_abort "xdotool is not installed — needed for keyboard and text input (pacman -S xdotool)"
  [ -n "$GUI_X_WINDOW" ] && return 0
  local w g
  for w in $(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --pid "$GUI_PID" 2>/dev/null); do
    g=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$w" | tail -1)
    case "$g" in *10x10*) ;; *) GUI_X_WINDOW=$w ;; esac   # skip the toolkit's 10×10 helpers
  done
  [ -n "$GUI_X_WINDOW" ] || gui_abort "no X11 window found for omriss pid $GUI_PID"
}

# ── isolation and lifecycle ──────────────────────────────────────────────────

# A fresh, isolated state for this run (rule: "Isolate every directory the app
# reads"). Relaunches within one run share it, so a close-and-reopen scenario
# still sees what the previous launch saved.
gui_init() {
  gui_require
  rm -rf "${OMRISS_GUI_WORK:?}/xdg"
  mkdir -p "$OMRISS_GUI_WORK"/xdg/config "$OMRISS_GUI_WORK"/xdg/state \
           "$OMRISS_GUI_WORK"/xdg/cache "$OMRISS_GUI_WORK"/xdg/data "$OMRISS_GUI_EVIDENCE"
  trap 'gui__cleanup' EXIT
  rm -f "$OMRISS_GUI_WORK/.ctrl-checked"
  if gui__private; then gui__private_start; gui__hold_client; fi
  # What marks a process as this run's in a core dump's record: it was started with this.
  GUI__STARTED=$(date +%s)
  if gui__private; then GUI__MARK="OMRISS_GUI_SESSION=$GUI_PRIVATE"
  else GUI__MARK="XDG_CONFIG_HOME=$OMRISS_GUI_WORK/xdg/config"; fi
  gui__dumps_are_recorded || gui_log "core dumps are NOT checked: they do not go to systemd-coredump here"
}

# What a run leaves behind it: nothing. A scenario with a trap of its own calls this in it, last: a run
# in which a process dumped core fails here.
gui__cleanup() {
  gui__chord_summary
  gui__stop_ours
  gui__release_client
  gui__private_stop
  gui__no_core_dumps
}

# ── one accessibility client for the whole run (task 033) ────────────────────
# A session with an assistive technology has a client on the accessibility bus; this harness's own readers (atspi_*.py) come and go, and
# between two of them there is none. GTK 3 then crashes now and then while a key is dispatched: its bridge removes the key listener when the
# last client leaves, in the middle of a key press (task 032: 13 of 60 launches with the readers coming and going, 0 of 60 with one held).
# So a private run holds one, from before the application starts to after it has stopped (atspi_hold.py). OMRISS_GUI_HOLD_CLIENT=0 runs
# without it: scripts/gui/measure-launch-crash.sh does, to reproduce the crash. In `session` mode the owner's own session is not touched.
GUI__HOLDER=""
gui__hold_client() {
  gui__private || return 0
  [ "${OMRISS_GUI_HOLD_CLIENT:-1}" = 1 ] || { gui_log "no accessibility client is held (OMRISS_GUI_HOLD_CLIENT=0)"; return 0; }
  : >"$GUI_PRIVATE/hold.log"
  python3 -I "$GUI_DIR/atspi_hold.py" >"$GUI_PRIVATE/hold.log" 2>&1 &
  GUI__HOLDER=$!
  gui_wait_until "the held accessibility client" grep -q '^held' "$GUI_PRIVATE/hold.log"
}
gui__release_client() {
  [ -z "$GUI__HOLDER" ] || { kill "$GUI__HOLDER" 2>/dev/null; wait "$GUI__HOLDER" 2>/dev/null; }
  GUI__HOLDER=""
}

# ── core dumps (RFC-087 §10) ─────────────────────────────────────────────────
# A WebKitWebProcess that aborts takes the page with it, and a scenario can go on, reading files and
# an empty window, and pass. So the system's own record is asked, for this run's processes only.

GUI__STARTED=""
GUI__MARK=""

gui__dumps_are_recorded() {
  command -v journalctl >/dev/null 2>&1 && grep -q systemd-coredump /proc/sys/kernel/core_pattern
}

# "name (signal)" of each of this run's processes that dumped core, one to a line.
gui__core_dumps() {
  [ -n "$GUI__STARTED" ] && gui__dumps_are_recorded || return 0
  local i
  # The record is written by a systemd-coredump that may still be at work.
  sleep 0.5
  for i in $(seq 100); do pgrep -x systemd-coredum >/dev/null 2>&1 || break; sleep 0.1; done
  journalctl -q --no-pager --all -o json --since "@$GUI__STARTED" \
      MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1 2>/dev/null | python3 -I -c '
import json, sys
for line in sys.stdin:
    record = json.loads(line)
    environ = record.get("COREDUMP_ENVIRON") or ""
    if isinstance(environ, list):
        environ = bytes(environ).decode("utf-8", "replace")
    if sys.argv[1] in environ.split("\n"):
        print(record.get("COREDUMP_COMM", "?"), "(%s)" % record.get("COREDUMP_SIGNAL_NAME", "?"))
' "$GUI__MARK"
}

gui__no_core_dumps() {
  local dumps
  dumps=$(gui__core_dumps)
  GUI__STARTED=""
  [ -z "$dumps" ] || {
    printf '  ABORT: a process of this run dumped core: %s\n' "$(printf '%s' "$dumps" | paste -sd, -)" >&2
    exit 1
  }
}

# The omriss processes a run has to reckon with: in a private session, only its own (an
# omriss open on the desktop is not in the way, and is never touched).
gui__pids() {
  local p
  for p in $(pgrep -x omriss); do
    if ! gui__private || { tr '\0' '\n' < "/proc/$p/environ"; } 2>/dev/null | grep -qxF "OMRISS_GUI_SESSION=${OMRISS_GUI_SESSION:-}"; then
      printf '%s\n' "$p"
    fi
  done
}

gui__process_count() { gui__pids | grep -c . || true; }

# The niri ids of every Omriss window.
#
# Matched by app_id, NOT by pid, deliberately: omriss runs on the X11 backend,
# and to niri an X11 window is a surface created by xwayland-satellite, so niri
# reports *satellite's* pid for it, never the application's. Verified on
# 2026-11-07 with glxgears: niri said pid 1731, glxgears was 4117642. Matching
# niri windows by the app's pid therefore never matches anything.
#
# The rule's purpose — never act on a stale window — is met another way: launch
# refuses unless there are zero Omriss windows, then requires exactly one, so
# the window that appears is provably ours. The X11 window used for input *is*
# chosen by the real pid (gui_require_input), because X clients set
# _NET_WM_PID themselves.
gui__omriss_windows() {
  if gui__private; then
    local pid w g found=""
    for pid in $(gui__pids); do
      for w in $(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --onlyvisible --pid "$pid" 2>/dev/null); do
        g=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$w" | tail -1)
        case "$g" in *10x10*) ;; *) found="${found:+$found }$w" ;; esac
      done
    done
    printf '%s' "$found"
    return 0
  fi
  niri msg --json windows | python3 -I -c '
import json, sys
print(" ".join(str(w["id"]) for w in json.load(sys.stdin) if w.get("app_id") == "Omriss"))'
}

gui__one_process() { [ "$(gui__process_count)" = 1 ]; }
gui__no_process()  { [ "$(gui__process_count)" = 0 ]; }
gui__one_window()  { local ids; ids=$(gui__omriss_windows); [ -n "$ids" ] && [ "${ids// /}" = "$ids" ]; }
gui__no_window()   { [ -z "$(gui__omriss_windows)" ]; }

# gui__spawn FILE LOG — start one omriss, in the background, with FILE (or none) and its output in LOG. The one place that
# builds an instance's environment: gui_launch (the first) and `regress-second-launch.sh` (RFC-074 §21.2.3: the second, which `gui_launch` refuses on purpose).
gui__spawn() {
  local file=$1 log=$2
  # The locale is pinned by unsetting LC_ALL / LC_MESSAGES / LANGUAGE as well as
  # setting LANG: on a machine whose shell sets LC_* to Japanese, LANG alone is
  # overridden and the run silently comes up in the wrong language.
  #
  # The theme is pinned the same way, with GTK_THEME. On the X11 backend the page's
  # `prefers-color-scheme` follows GTK's own settings, which the isolated
  # XDG_CONFIG_HOME hides — so without this an instance is always light, whatever the
  # desktop says. GTK_THEME overrides those settings for this one process and
  # touches nothing outside it (Task 025).
  local home=()
  if gui__private; then home=(HOME="$GUI_PRIVATE/home"); fi
  env -u WAYLAND_DISPLAY -u LC_ALL -u LC_MESSAGES -u LANGUAGE "${home[@]}" \
    XDG_CONFIG_HOME="$OMRISS_GUI_WORK/xdg/config" \
    XDG_STATE_HOME="$OMRISS_GUI_WORK/xdg/state" \
    XDG_CACHE_HOME="$OMRISS_GUI_WORK/xdg/cache" \
    XDG_DATA_HOME="$OMRISS_GUI_WORK/xdg/data" \
    GDK_BACKEND=x11 DISPLAY="$OMRISS_GUI_DISPLAY" LANG="$OMRISS_GUI_LANG" \
    GTK_THEME="Adwaita:$OMRISS_GUI_THEME" \
    setsid "$OMRISS_BIN" ${file:+"$file"} >"$log" 2>&1 &
}

# gui_launch [FILE] — exactly one isolated instance, on the X11 backend. With no
# FILE (or an empty one) the application starts on its welcome screen.
gui_launch() {
  local file=${1:-}
  # An empty FILE launches with no argument: the welcome screen.
  [ -z "$file" ] || [ -f "$file" ] || gui_abort "no such file to open: $file"
  case "$OMRISS_GUI_THEME" in
    light|dark) ;;
    *) gui_abort "OMRISS_GUI_THEME must be 'light' or 'dark', not '$OMRISS_GUI_THEME'" ;;
  esac
  # Rule "One instance only": require zero before starting. Refusing here also
  # protects an omriss the user has open — this harness never stops that one.
  ! gui__private || [ -n "$GUI_PRIVATE" ] || gui_abort "call gui_init before gui_launch"
  gui__no_process || gui_abort "an omriss process is already running; close it first"
  gui__no_window  || gui_abort "an Omriss window already exists; close it first"

  gui__spawn "$file" "$OMRISS_GUI_WORK/omriss.log"

  gui_wait_until "exactly one omriss process" gui__one_process
  GUI_PID=$(gui__pids)
  # Zero before and exactly one after: the window is provably this run's.
  gui_wait_until "exactly one Omriss window" gui__one_window
  if gui__private; then GUI_X_WINDOW=$(gui__omriss_windows)
  else GUI_NIRI_ID=$(gui__omriss_windows); GUI_X_WINDOW=""
  fi
  # Registration on the accessibility bus can lag the window.
  local rc=0
  python3 -I "$GUI_DIR/atspi_text.py" omriss frame '' >/dev/null 2>&1 || rc=$?
  [ "$rc" -ne 2 ] || gui_abort "omriss never appeared on the accessibility bus"
  # The window and the bus registration both precede the WebView's content, so
  # a scenario's first read could race it (seen on a cold first launch of a
  # fresh build). The toolbar is rendered whatever is open: wait for it.
  # Match the role, not its name: the name is a translated label ("File",
  # "ファイル"), so a name match times out on every non-English run, and it is
  # the vestigial label RFC-060's P-4 will change.
  # A scenario that starts with a modal dialog (a file that cannot be opened) has no
  # toolbar in the accessible tree: a modal hides everything behind it. It names what
  # to wait for instead, in OMRISS_GUI_READY (e.g. "[dialog]").
  gui_wait_until "the application's content is in the accessible tree" gui_tree_has "${OMRISS_GUI_READY:-[tool bar]}"
  # With no window manager nothing puts the new window on the screen or gives it the
  # keyboard.
  if gui__private; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowmove --sync "$GUI_X_WINDOW" 0 0
    gui_focus_window
  fi
  gui_log "launched: zero instances before, pid $GUI_PID, window ${GUI_NIRI_ID:-$GUI_X_WINDOW}"
  [ -z "$file" ] || gui__check_ctrl
}

gui__stop_ours() {
  [ -n "$GUI_PID" ] || return 0
  kill "$GUI_PID" 2>/dev/null || true
  local deadline=$((SECONDS + OMRISS_GUI_TIMEOUT))
  while kill -0 "$GUI_PID" 2>/dev/null && [ "$SECONDS" -lt "$deadline" ]; do sleep 0.2; done
  GUI_PID=""
  GUI_NIRI_ID=""
  GUI_X_WINDOW=""
}

# gui_quit — stop this run's instance and assert none remains.
gui_quit() {
  gui__stop_ours
  gui_wait_until "no omriss process" gui__no_process
  gui_wait_until "no Omriss window" gui__no_window
  gui_log "stopped: zero instances after"
}

# ── reading the application ──────────────────────────────────────────────────

gui_tree() { python3 -I "$GUI_DIR/atspi_probe.py" omriss; }

# gui_tree_has TEXT — the accessible tree contains TEXT (fixed string).
gui_tree_has() { local t; t=$(gui_tree) || return 1; grep -qF -- "$1" <<<"$t"; }

# gui_page_says PHRASE — some text of the page holds PHRASE, whole (see atspi_has_text.py): for words that stand further down the
# page than the 160 characters of a node's text that the tree prints.
gui_page_says() { python3 -I "$GUI_DIR/atspi_has_text.py" omriss "$1"; }

# gui_text ROLE NAME_PREFIX — the full text of a node (see atspi_text.py).
gui_text() { python3 -I "$GUI_DIR/atspi_text.py" omriss "$1" "$2"; }

# gui_caret ROLE NAME_PREFIX — "OFFSET LENGTH": where the caret of a text node is, and how long its text is (see
# atspi_caret.py). At the end when the two are equal.
gui_caret() { python3 -I "$GUI_DIR/atspi_caret.py" omriss "$1" "$2"; }

# gui_text_contains ROLE NAME_PREFIX TEXT
gui_text_contains() { local t; t=$(gui_text "$1" "$2" 2>/dev/null) || return 1; grep -qF -- "$3" <<<"$t"; }

# gui_sha FILE — the evidence for "unchanged" (rule: prefer byte comparison).
gui_sha() { sha256sum "$1" | cut -d' ' -f1; }

# gui_bytes FILE — the file's bytes with line endings visible, for a log.
gui_bytes() {
  python3 -I -c 'import sys; print(repr(open(sys.argv[1], "rb").read().decode("utf-8")))' "$1"
}

# gui_shot NAME — a capture of this run's window into the evidence directory.
# Only where a picture is itself the evidence (rule: "Evidence answers a question").
gui_shot() {
  local path="$OMRISS_GUI_EVIDENCE/$1.png"
  rm -f "$path"
  if gui__private; then
    command -v import >/dev/null 2>&1 || gui_abort "ImageMagick's import is needed for a screenshot"
    gui__window_on_display || gui_abort "a screenshot would be cut: the window is not wholly on the display \
($(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$GUI_X_WINDOW" | tr '\n' ' '), display $(gui__display_size))"
    DISPLAY=$OMRISS_GUI_DISPLAY import -window "$GUI_X_WINDOW" "$path"
  else
    niri msg action screenshot-window --id "$GUI_NIRI_ID" --path "$path" >/dev/null
  fi
  gui_wait_until "screenshot written: $path" test -s "$path"
  gui_log "captured $path"
}

# gui__window_on_display — the window under test lies wholly on the private display.
gui__window_on_display() {
  local X Y WIDTH HEIGHT W H
  eval "$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry --shell "$GUI_X_WINDOW" | grep -E '^(X|Y|WIDTH|HEIGHT)=[0-9-]+$')"
  read -r W H <<<"$(gui__display_size)"
  [ "$X" -ge 0 ] && [ "$Y" -ge 0 ] && [ $((X + WIDTH)) -le "$W" ] && [ $((Y + HEIGHT)) -le "$H" ]
}

# gui_window_title — the title of this run's window.
gui_window_title() {
  if gui__private; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowname "$GUI_X_WINDOW"
    return
  fi
  niri msg --json windows | python3 -I -c 'import json,sys; ids=sys.argv[1]; print(next((w["title"] for w in json.load(sys.stdin) if str(w["id"])==ids), ""))' "$GUI_NIRI_ID"
}

# ── the native file chooser ──────────────────────────────────────────────────

# The chooser is the xdg portal's: GTK's in a private session, whatever the desktop
# provides in `session` mode (needs wtype there: it is a native Wayland window).
gui__chooser_window() {
  if gui__private; then
    local w g
    # By class: the portal's chooser has no title that `search --name` can see.
    for w in $(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --onlyvisible --class '.' 2>/dev/null); do
      [ "$w" != "$GUI_X_WINDOW" ] || continue
      g=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$w" | tail -1)
      case "$g" in *10x10*) ;; *) printf '%s' "$w"; return 0 ;; esac
    done
    return 1
  fi
  local id
  id=$(niri msg --json windows | python3 -I -c 'import json,sys; ids=[w["id"] for w in json.load(sys.stdin) if w["title"]=="Files" and w["is_focused"]]; print(ids[0] if ids else "")')
  [ -n "$id" ] && printf '%s' "$id"
}

gui__chooser_return() {
  if gui__private; then DISPLAY=$OMRISS_GUI_DISPLAY xdotool key Return; else wtype -k Return; fi
}

# gui_choose_file PATH TITLE_PART — after the chooser was asked for: type PATH into it
# and wait for omriss's title to contain TITLE_PART.
gui_choose_file() {
  local path=$1 want=$2 chooser=""
  for _ in $(seq 60); do
    chooser=$(gui__chooser_window) && break
    sleep 0.25
  done
  [ -n "$chooser" ] || gui_abort "no file chooser window opened (a portal is needed)"
  sleep 1
  if gui__private; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus --sync "$chooser"
    gui__xkey - ctrl+l; sleep 0.7
    gui__xtype - "$path"; sleep 0.7
  else
    wtype -M ctrl l -m ctrl; sleep 0.7
    wtype "$path"; sleep 0.7
  fi
  gui__chooser_return
  local tries=0
  until [[ "$(gui_window_title)" == *"$want"* ]]; do
    tries=$((tries + 1))
    [ "$tries" -ne 12 ] || gui__chooser_return   # the first Return accepted the completion only
    [ "$tries" -lt 80 ] || gui_abort "the chooser did not open $path (title now: $(gui_window_title))"
    sleep 0.25
  done
  if gui__private; then gui_focus_window; fi
}

# ── acting on the application ────────────────────────────────────────────────

# gui_press ROLE NAME_PREFIX — invoke a node's default action through AT-SPI,
# as an assistive technology would. Follow it with gui_wait_until on the effect
# you expect: a press that "worked" but changed nothing is the failure to catch.
gui_press() {
  python3 -W ignore -I "$GUI_DIR/atspi_act.py" omriss "$1" "$2" >/dev/null 2>&1 \
    || gui_abort "nothing to press: $1 '$2'"
}

# gui_focus_window — give this run's window keyboard focus, and verify it got
# it, before any keystroke (rule: input must reach the window under test).
gui_focus_window() {
  if gui__private; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowfocus --sync "$GUI_X_WINDOW"
    [ "$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowfocus)" = "$GUI_X_WINDOW" ] \
      || gui_abort "the window under test has no focus"
    return 0
  fi
  niri msg action focus-window --id "$GUI_NIRI_ID" >/dev/null
  local focused
  focused=$(niri msg --json focused-window | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["id"])')
  [ "$focused" = "$GUI_NIRI_ID" ] || gui_abort "focus is on window $focused, not $GUI_NIRI_ID"
}

# gui__node_focused ROLE NAME_PREFIX — the tree reports that node as focused.
gui__node_focused() {
  local t; t=$(gui_tree) || return 1
  grep -F -- "[$1] '$2" <<<"$t" | grep -q 'focused'
}

# gui_focused — print the node(s) the tree reports as focused, one per line as
# `[role] 'name'`. Prints nothing when none is: "no node is focused" is the F-4
# defect (RFC-060), so an empty result is an answer, not a failure. Walks the
# whole tree; see atspi_focused.py.
gui_focused() { python3 -I "$GUI_DIR/atspi_focused.py" omriss; }

# gui_focused_is ROLE NAME_PREFIX — exactly one node is focused, and it is that
# one. The assertion a focus transition wants: "one node, the expected one".
gui_focused_is() {
  local got; got=$(gui_focused) || return 1
  [ "$(grep -c . <<<"$got")" = 1 ] && grep -qF -- "[$1] '$2" <<<"$got"
}

# gui_focused_within ROLE NAME_PREFIX — exactly one node is focused, and it sits
# inside the node `[ROLE] 'NAME_PREFIX…'` (a dialog, a menu, a landmark). The
# assertion for "focus never left the overlay", which a name match cannot make:
# a palette command and a toolbar button can share a name.
gui_focused_within() {
  local got; got=$(python3 -I "$GUI_DIR/atspi_focused.py" omriss --ancestors) || return 1
  [ "$(grep -c . <<<"$got")" = 1 ] && grep -qF -- " < [$1] '$2" <<<"$got"
}

# gui_focused_none — no node is focused.
gui_focused_none() { [ -z "$(gui_focused)" ]; }

# gui_focus_node ROLE NAME_PREFIX — move keyboard focus to a node through AT-SPI
# and assert that it arrived.
gui_focus_node() {
  python3 -W ignore -I "$GUI_DIR/atspi_act.py" omriss "$1" "$2" --focus >/dev/null 2>&1 \
    || gui_abort "nothing to focus: $1 '$2'"
  gui_wait_until "$1 '$2' has focus" gui__node_focused "$1" "$2"
}

# gui__xkey TARGET [OPTIONS] KEY... — xdotool key names to TARGET (a window id, or - for the window that
# has the focus). A chord with a modifier gets it from XKB, not from the press xdotool injects: since
# Xwayland 26.1.0 an injected Control press no longer changes the server's modifier state, so Ctrl+P
# arrived as a P (RFC-081 §12.5). The modifiers are locked around the key and released after it, and a
# failed key never leaves one locked. OMRISS_GUI_MODS=xtest sends the plain way: the self-check's red proof.
# gui__xtype TARGET TEXT — type TEXT as `xdotool type` does, but a character that needs Shift (a capital, `_`, `:` ...)
# goes through gui__xkey, which locks the modifier: since Xwayland 26.1.0 `xdotool type` sends it without Shift ("D" as
# "d", so a path with Desktop in it was not the path). TARGET is a window, or - for the one that has the focus.
gui__xtype() {
  local target=$1 text=$2 run="" i c key
  local to=()
  [ "$target" = - ] || to=(--window "$target")
  _flush() { [ -z "$run" ] || DISPLAY=$OMRISS_GUI_DISPLAY xdotool type "${to[@]}" --delay 40 -- "$run"; run=""; }
  for ((i = 0; i < ${#text}; i++)); do
    c=${text:i:1}
    case "$c" in
      [A-Z]) key="shift+${c,,}" ;;
      '_') key=shift+minus ;;  ':') key=shift+semicolon ;;  '~') key=shift+grave ;;  '+') key=shift+equal ;;
      '"') key=shift+apostrophe ;;  '?') key=shift+slash ;;  '(') key=shift+9 ;;  ')') key=shift+0 ;;
      '!') key=shift+1 ;;  '@') key=shift+2 ;;  '#') key=shift+3 ;;  '&') key=shift+7 ;;  '*') key=shift+8 ;;
      *) run+=$c; continue ;;
    esac
    _flush
    gui__xkey "$target" "$key"
    sleep 0.04
  done
  _flush
  unset -f _flush
}

# gui__xkey TARGET [OPTIONS] KEY... — send the keys; and after each ENGINE CHORD (Ctrl+A, Ctrl+End, Ctrl+Home) read its effect
# through the page and abort at that key, naming the chord, if it had none (RFC-090 §23, decision 2). The engine now and
# then takes such a chord and does nothing (RFC-090 §22), and a test that goes on after a key that did nothing misleads:
# it fails later, somewhere else, or passes by chance. Keys that are not these chords are sent as they were, in one call.
gui__xkey() {
  local target=$1; shift
  local opts=() batch=() k
  while [ $# -gt 0 ]; do
    case "$1" in
      --delay|--repeat|--repeat-delay) opts+=("$1" "$2"); shift 2 ;;
      --*) opts+=("$1"); shift ;;
      *) break ;;
    esac
  done
  for k in "$@"; do
    batch+=("$k")
    gui__is_chord "$k" || continue
    gui__xkey_send "$target" "${opts[@]}" "${batch[@]}" || return
    batch=()
    if ! gui__chord_check "$k" 2; then
      gui__chord_note miss "$k"
      gui_abort "$GUI_CHORD_SAYS (RFC-090 §23: a key that did nothing fails the test at that key; \`gui_key_retry\` is for a scenario that is about something else)
$(gui__chord_evidence)"
    fi
    gui__chord_note ok "$k"
    gui_log "ok: $k: $GUI_CHORD_SAYS"
  done
  [ "${#batch[@]}" -eq 0 ] || gui__xkey_send "$target" "${opts[@]}" "${batch[@]}"
}

# The chord log (RFC-090 §24): one line for every press of an engine chord that was checked, `LABEL PID ok|miss KEY` (the label is the script, or OMRISS_GUI_CHORD_LABEL when one script is run on two builds), so
# that a run can say how often the engine took a chord and did nothing (the evidence RFC-081 §12.3's Sticky Keys lead
# needs). OMRISS_GUI_CHORD_LOG names a file a whole suite shares (`run-suite.sh`); without it each script keeps its own
# and removes it when it ends. `gui__chord_summary` (at the end of every script, from the exit trap) prints this script's
# own counts.
gui__chord_log() { printf '%s' "${OMRISS_GUI_CHORD_LOG:-$OMRISS_GUI_WORK/chord-log.$$}"; }
gui__chord_note() { # ok|miss KEY
  mkdir -p "$OMRISS_GUI_WORK" 2>/dev/null
  printf '%s %s %s %s\n' "${OMRISS_GUI_CHORD_LABEL:-$(basename "$0")}" "$$" "$1" "$2" >>"$(gui__chord_log)"
}
gui__chord_summary() {
  local log; log=$(gui__chord_log)
  [ -f "$log" ] || return 0
  local checked missed
  checked=$(awk -v p="$$" '$2 == p' "$log" | wc -l)
  missed=$(awk -v p="$$" '$2 == p && $3 == "miss"' "$log" | wc -l)
  if [ "$checked" -gt 0 ]; then gui_log "chords: $checked presses checked, $missed missed ($(awk -v p="$$" '$2 == p && $3 == "miss" { printf "%s ", $4 }' "$log" | sed 's/ $//'))"; fi
  [ -n "${OMRISS_GUI_CHORD_LOG:-}" ] || rm -f "$log"
}

# The keys that are engine chords: Ctrl+A, Ctrl+End, Ctrl+Home, with nothing else held (atspi_chord.py has the rule).
gui__is_chord() { python3 -I "$GUI_DIR/atspi_chord.py" --is-chord "$1"; }

# gui__chord_evidence — what to know about a chord that did nothing (RFC-090 §24.2): the page's last 20 `LATELOG` lines (a build
# from build-late-typing.sh has them), the modifiers the X server holds (base, latched, locked), and the window that has the
# focus, by the X server and by the compositor. Printed as the body of the failure message; each part says when it cannot be read.
gui__chord_evidence() {
  local log="$OMRISS_GUI_WORK/omriss.log" lines xf xn
  lines=$(grep -a '^LATELOG ' "$log" 2>/dev/null | tail -n 20)
  if [ -n "$lines" ]; then
    printf 'the page'"'"'s last 20 LATELOG lines:\n'; sed 's/^/    /' <<<"$lines"
  else
    printf 'the page'"'"'s LATELOG lines: none (this build does not log, or the log is not at %s)\n' "$log"
  fi
  printf '%s\n' "$(DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xmods.py" state 2>&1 | tail -n 1)"
  xf=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowfocus 2>/dev/null) || xf=""
  if [ -n "$xf" ]; then
    xn=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowname "$xf" 2>/dev/null) || xn=""
    printf 'focus, X server: window %s "%s" (omriss window: %s)\n' "$xf" "$xn" "${GUI_X_WINDOW:-unknown}"
  else
    printf 'focus, X server: no window has it\n'
  fi
  if command -v niri >/dev/null 2>&1 && [ -n "${NIRI_SOCKET:-${OMRISS_GUI_OWNER_NIRI_SOCKET:-}}" ]; then
    printf 'focus, compositor: %s\n' "$(NIRI_SOCKET="${NIRI_SOCKET:-$OMRISS_GUI_OWNER_NIRI_SOCKET}" niri msg --json windows 2>/dev/null | python3 -I -c '
import json, sys
try:
    ws = json.load(sys.stdin)
except Exception:
    print("not readable"); raise SystemExit
f = [w for w in ws if w.get("is_focused")]
print("window %s (%s) \"%s\"" % (f[0].get("id"), f[0].get("app_id"), f[0].get("title")) if f else "no window has it")' 2>/dev/null)"
  else
    printf 'focus, compositor: not asked (no niri, or no compositor socket in this session)\n'
  fi
}

# gui__chord_check KEY SECONDS — read what KEY did to the field that has the keyboard; wait up to SECONDS for it. Sets
# GUI_CHORD_SAYS to the answer (the effect, or why there was none). Nonzero when it had none.
gui__chord_check() {
  local out rc
  out=$(python3 -I "$GUI_DIR/atspi_chord.py" omriss "$1" --wait "$2" 2>&1); rc=$?
  GUI_CHORD_SAYS=${out#ok }
  return "$rc"
}

gui__xkey_send() {
  local target=$1; shift
  local to=()
  [ "$target" = - ] || to=(--window "$target")
  if ! gui__private || [ "${OMRISS_GUI_MODS:-xkb}" = xtest ]; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool key "${to[@]}" "$@"
    return
  fi
  local opts=() plain=() k mask rc=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --delay|--repeat|--repeat-delay) opts+=("$1" "$2"); shift 2 ;;
      --*) opts+=("$1"); shift ;;
      *) break ;;
    esac
  done
  for k in "$@"; do
    mask=$(DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xmods.py" mask "$k") || return 1
    if [ "$mask" = 0 ]; then plain+=("$k"); continue; fi
    # What is waiting goes first, in order.
    if [ "${#plain[@]}" -gt 0 ]; then
      DISPLAY=$OMRISS_GUI_DISPLAY xdotool key "${to[@]}" "${opts[@]}" "${plain[@]}" || rc=$?
      plain=()
    fi
    DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xmods.py" lock "$mask" || return 1
    sleep 0.1
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool key "${to[@]}" "${opts[@]}" "$k" || rc=$?
    sleep 0.1
    DISPLAY=$OMRISS_GUI_DISPLAY python3 -I "$GUI_DIR/xmods.py" unlock "$mask" || rc=$?
  done
  if [ "${#plain[@]}" -gt 0 ]; then
    DISPLAY=$OMRISS_GUI_DISPLAY xdotool key "${to[@]}" "${opts[@]}" "${plain[@]}" || rc=$?
  fi
  return "$rc"
}

# gui_key KEY... — xdotool key names, e.g. `gui_key ctrl+s`. A Ctrl+A, Ctrl+End or Ctrl+Home is checked for its effect
# (gui__xkey): a test fails at the key that did nothing.
gui_key() {
  gui_require_input
  gui_focus_window
  gui__xkey "$GUI_X_WINDOW" "$@"
}

# gui_key_retry TRIES KEY — an engine chord (Ctrl+End, say) pressed again until it has its effect, at most TRIES times,
# each miss said. For a scenario that is about something else and needs the caret at the end (RFC-090 §22: the key is the
# same pressed twice); every other use of the chord is `gui_key`, which fails at the first miss.
gui_key_retry() {
  local tries=$1 key=$2 i
  gui__is_chord "$key" || gui_abort "gui_key_retry: $key is not an engine chord (Ctrl+A, Ctrl+End, Ctrl+Home)"
  [ "$tries" -ge 1 ] && [ "$tries" -le 3 ] || gui_abort "gui_key_retry: at most three presses (RFC-090 §24), not $tries"
  gui_require_input
  gui_focus_window
  for i in $(seq 1 "$tries"); do
    gui__xkey_send "$GUI_X_WINDOW" "$key"
    if gui__chord_check "$key" 0.6; then
      gui__chord_note ok "$key"
      [ "$i" = 1 ] || gui_log "ok: $key: $GUI_CHORD_SAYS, after $i presses"
      return 0
    fi
    gui__chord_note miss "$key"
    gui_log "$key did nothing (press $i of $tries): $GUI_CHORD_SAYS"
  done
  gui_abort "$GUI_CHORD_SAYS, in $tries presses
$(gui__chord_evidence)"
}

# The tree was read, it is this application's (its toolbar is in it), and no dialog is open. By role, not by a
# name: the words are the interface's, in whatever language it is in (RFC-079 §11).
gui__quick_actions_closed() {
  local t; t=$(gui_tree 2>/dev/null) || return 1
  grep -qF -- "[tool bar]" <<<"$t" && ! grep -qF -- "[dialog]" <<<"$t"
}

# The harness can send Ctrl on this display (RFC-081 §12.5): Ctrl+P opens Quick Actions (a dialog, whatever it is
# called in the interface's language). A run that cannot
# fails here, at once, with the words below, and never as a failure of omriss. Once a run, after its first
# launch of a document; not where Ctrl+P is not Quick Actions (a modal dialog at the start).
gui__check_ctrl() {
  gui__private || return 0
  [ -z "${OMRISS_GUI_READY:-}" ] || return 0
  [ ! -e "$OMRISS_GUI_WORK/.ctrl-checked" ] || return 0
  : >"$OMRISS_GUI_WORK/.ctrl-checked"
  gui_key ctrl+p
  local deadline=$((SECONDS + 4))
  until gui_tree_has "[dialog]"; do
    [ "$SECONDS" -lt "$deadline" ] \
      || gui_abort "the harness cannot send Ctrl on this display: Ctrl+P did not open Quick Actions (Xwayland 26.1.0 and later ignore an injected Control press; scripts/gui/xmods.py sets it through XKB, RFC-081 §12.5)"
    sleep 0.2
  done
  gui_key Escape
  gui_wait_until "Quick Actions is closed again" gui__quick_actions_closed
  gui_log "ok: the harness sends Ctrl (Ctrl+P opened Quick Actions)"
}

# gui_type_into ROLE NAME_PREFIX TEXT — replace the field's content with TEXT
# and assert the text actually landed. A script that types and never checks
# produced a confident, meaningless run in RFC-071's evidence; this one cannot.
gui_type_into() {
  local role=$1 name=$2 text=$3
  gui_require_input
  gui_focus_node "$role" "$name"
  gui_focus_window
  # Ctrl+A is not what this helper is about: pressed again, at most three times (RFC-090 §24), each miss counted.
  # `GUI_STRICT_CHORDS=1` (regress-chords.sh, whose subject the chord is) sends it strict: the first miss is a red.
  if [ "${GUI_STRICT_CHORDS:-}" = 1 ]; then gui__xkey "$GUI_X_WINDOW" ctrl+a; else gui_key_retry 3 ctrl+a; fi
  gui__xtype "$GUI_X_WINDOW" "$text"
  gui_wait_until "typed text reached $role '$name'" gui_text_contains "$role" "$name" "$text"
}
