#!/usr/bin/env bash
# RFC-074 §17, PR 2b: the accessible tree of ANY Flatpak application, in the private session of this harness: the control for
# G5. If a known accessible application shows its tree here, the session is a desktop's enough and an empty tree is a fact
# about the application; if it shows none, the harness is at fault.
#
#     bash scripts/gui/measure-flatpak-a11y.sh APP_ID AT_SPI_NAME [ARGUMENT...]
#     OMRISS_FLATPAK_RUN_ARGS='--env=...' bash scripts/gui/measure-flatpak-a11y.sh ...     (extra `flatpak run` options)
#     OMRISS_A11Y_ABUS=desktop ...      the accessibility bus is brought up as a desktop's is (see below)
#     OMRISS_A11Y_LABEL=name OMRISS_A11Y_MONITOR=1 ...   (RFC-074 §23.3) keep this run's logs under that name: the run's own log
#                                       (with `--log-a11y-bus` in OMRISS_FLATPAK_RUN_ARGS, the proxy's rulings) as
#                                       evidence/a11y-runlog-<name>.txt, and every call to the Flatpak portal's Spawn that the
#                                       session bus saw (dbus-monitor, arguments in full) as evidence/a11y-spawn-<name>.txt
#
# Prints the tree (`atspi_probe.py`) and `RESULT` lines: the applications on the registry, and how many lines the tree of the
# application has. Writes the tree to evidence/a11y-<APP_ID>.txt. Read-only for the application.
#
#   APP_ID       the installed Flatpak application (user installation, or FLATPAK_USER_DIR); or `native`: the ARGUMENTs are a
#                command, run on the host in the same private session (the comparison of a program with and without the sandbox)
#   AT_SPI_NAME  a part of the name the application has on the accessibility registry ("omriss", "mousepad")
set -uo pipefail
export OMRISS_GUI_FLATPAK=1
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

APP=${1:?usage: measure-flatpak-a11y.sh APP_ID AT_SPI_NAME [ARGUMENT...]}
NAME=${2:?usage: measure-flatpak-a11y.sh APP_ID AT_SPI_NAME [ARGUMENT...]}
shift 2
: "${FLATPAK_USER_DIR:=$HOME/.local/share/flatpak}"; export FLATPAK_USER_DIR
[ "$APP" = native ] || flatpak info "$APP" >/dev/null 2>&1 || { echo "  ABORT: $APP is not installed" >&2; exit 1; }
gui_init
trap 'gui__cleanup' EXIT
OUT="$OMRISS_GUI_EVIDENCE/a11y-$APP.txt"
LABEL=${OMRISS_A11Y_LABEL:-run}
MON=""
if [ "${OMRISS_A11Y_MONITOR:-}" = 1 ]; then
  dbus-monitor --session "type='method_call',interface='org.freedesktop.portal.Flatpak',member='Spawn'" \
    >"$OMRISS_GUI_EVIDENCE/a11y-spawn-$LABEL.txt" 2>&1 &
  MON=$!
fi

# As regress-flatpak.sh: the processes of a sandbox are not this harness' own; its window is the one on the private display.
gui__process_count() { flatpak ps --columns=application 2>/dev/null | grep -cx "$APP" || true; }
gui__pids() { flatpak ps --columns=application 2>/dev/null | grep -x "$APP" || true; }
gui__omriss_windows() {
  local w g found=""
  for w in $(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --onlyvisible --name '.' 2>/dev/null); do
    g=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$w" | tail -1)
    case "$g" in *10x10*|*1x1*) ;; *) found="${found:+$found }$w" ;; esac
  done
  printf '%s' "$found"
}
gui__stop_ours() { flatpak kill "$APP" >/dev/null 2>&1 || true; }

# `flatpak run` in this private session, as regress-flatpak.sh does.
if [ "$APP" = native ]; then
  gui__stop_ours() { [ -z "${NATIVE_PID:-}" ] || kill "$NATIVE_PID" 2>/dev/null || true; }
  env -u WAYLAND_DISPLAY -u LC_ALL -u LC_MESSAGES -u LANGUAGE HOME="$GUI_PRIVATE/home" DISPLAY="$OMRISS_GUI_DISPLAY" \
    GDK_BACKEND=x11 LANG="$OMRISS_GUI_LANG" setsid "$@" >"$OMRISS_GUI_WORK/flatpak-a11y-run.log" 2>&1 &
  NATIVE_PID=$!
else
env -u WAYLAND_DISPLAY -u LC_ALL -u LC_MESSAGES -u LANGUAGE HOME="$GUI_PRIVATE/home" DISPLAY="$OMRISS_GUI_DISPLAY" \
  setsid flatpak run ${OMRISS_FLATPAK_RUN_ARGS:-} --env=GDK_BACKEND=x11 --env=LANG="$OMRISS_GUI_LANG" "$APP" "$@" \
  >"$OMRISS_GUI_WORK/flatpak-a11y-run.log" 2>&1 &
fi
gui_wait_until "a window of $APP" bash -c '[ -n "$(DISPLAY=$1 xdotool search --onlyvisible --name . 2>/dev/null | head -1)" ]' _ "$OMRISS_GUI_DISPLAY"
sleep "${OMRISS_A11Y_WAIT:-5}"

registry=$(python3 -I - <<'PY'
import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi
Atspi.init()
d = Atspi.get_desktop(0)
print("; ".join(repr(d.get_child_at_index(i).get_name()) for i in range(d.get_child_count()) if d.get_child_at_index(i)))
PY
)
printf 'RESULT registry   applications on the accessibility registry: %s\n' "$registry"
python3 -I "$GUI_DIR/atspi_probe.py" "$NAME" > "$OUT" 2>&1 || true
lines=$(grep -c '^\s*\[' "$OUT" || true)
printf 'RESULT tree       %s: %s lines in the tree of "%s" (%s)\n' "$APP" "$lines" "$NAME" "$OUT"
head -n 40 "$OUT"
# What the session's own services said (the document portal, the Flatpak portal), kept for the report.
cp "$GUI_PRIVATE/dbus.log" "$OMRISS_GUI_WORK/flatpak-a11y-session-bus.log" 2>/dev/null || true
[ -z "$MON" ] || kill "$MON" 2>/dev/null || true
cp "$OMRISS_GUI_WORK/flatpak-a11y-run.log" "$OMRISS_GUI_EVIDENCE/a11y-runlog-$LABEL.txt" 2>/dev/null || true
echo "--- the run's log:"; tail -n 8 "$OMRISS_GUI_WORK/flatpak-a11y-run.log"
