# shellcheck shell=bash
# The private session: the default of lib.sh (RFC-090 §8.4). Sourced by it, never alone.
#
# A run gets its own X server (a rootful Xwayland), its own D-Bus session, its own
# XDG_RUNTIME_DIR and HOME, and with them its own accessibility bus, file chooser and
# clipboard. Keys go only to the private X server, so the run needs neither the screen
# nor the keyboard of the session, and works while that is locked.
#
# The display is 1280×900. A tiling compositor gives the window a size of its own, and the
# display followed it: 1042 px wide, with the 1080 px application cut off at the right. So
# the size is set again through the compositor (niri; elsewhere, resize that window), and
# gui_shot refuses a window that is not wholly on the display.
#
# What it still takes from the session: Xwayland is a Wayland client of it, so ONE window
# opens on the desktop, and the compositor focuses it. Keys typed at the desktop would then
# go to the application under test (and be missing where they were meant): runs did fail
# that way. So the window that had the focus is given it back as soon as the display's
# window appears, before the application starts (niri; elsewhere, click away from it).
# Clicking into the window later does reach the test.

GUI_PRIVATE=""     # this run's directory; empty until gui__private_start
GUI__XWAYLAND=""

# The services the private bus may start. Everything else installed on the machine stays
# off it: with the system's own list, a file chooser started a sync client.
GUI__SERVICES=(org.a11y.Bus org.freedesktop.portal.Desktop org.freedesktop.impl.portal.desktop.gtk
  org.freedesktop.impl.portal.PermissionStore ca.desrt.dconf)

gui__atspi_registryd() {
  local p
  for p in /usr/lib/at-spi2-registryd /usr/libexec/at-spi2-registryd /usr/lib/at-spi2-core/at-spi2-registryd; do
    if [ -x "$p" ]; then printf '%s' "$p"; return 0; fi
  done
  return 1
}

gui__private_require() {
  local missing=()
  command -v Xwayland >/dev/null 2>&1 || missing+=("Xwayland — the private X server (xorg-xwayland)")
  [ -n "${WAYLAND_DISPLAY:-}" ] || missing+=("a Wayland session — Xwayland draws into one window of it")
  command -v xdotool >/dev/null 2>&1 || missing+=("xdotool — windows, focus and input (pacman -S xdotool)")
  command -v dbus-daemon >/dev/null 2>&1 || missing+=("dbus-daemon — the private bus (dbus)")
  gui__atspi_registryd >/dev/null || missing+=("at-spi2-registryd — at-spi2-core")
  if [ ${#missing[@]} -ne 0 ]; then
    printf '  ABORT: missing prerequisites of the private session:\n' >&2
    printf '    - %s\n' "${missing[@]}" >&2
    printf '  (OMRISS_GUI_MODE=session uses the running niri session instead.)\n' >&2
    exit 1
  fi
}

# The id of the desktop's focused window, if it can be asked (niri). Only the id is read.
gui__session_focus() {
  command -v niri >/dev/null 2>&1 || return 0
  niri msg --json focused-window 2>/dev/null \
    | python3 -I -c 'import json,sys; w=json.load(sys.stdin); print(w["id"] if w else "")' 2>/dev/null || true
}

# gui__session_give_focus_back ID — once the display's own window has appeared and taken
# the focus, focus window ID again.
gui__session_give_focus_back() {
  [ -n "$1" ] || { gui_log "the display's window may have the keyboard: click away from it"; return 0; }
  local i state
  for i in $(seq 50); do
    # Of the desktop's windows, only whether the display's own one is there, and focused.
    state=$(niri msg --json windows 2>/dev/null | python3 -I -c '
import json, sys
mine = [w for w in json.load(sys.stdin) if w.get("pid") == int(sys.argv[1])]
print("" if not mine else "focused" if mine[0].get("is_focused") else "open")' "$GUI__XWAYLAND" 2>/dev/null)
    case "$state" in
      focused) niri msg action focus-window --id "$1" >/dev/null 2>&1; return 0 ;;
      open) [ "$i" -lt 10 ] || return 0 ;;
    esac
    sleep 0.05
  done
}

GUI__DISPLAY_W=1280
GUI__DISPLAY_H=900

gui__display_size() { DISPLAY=$OMRISS_GUI_DISPLAY xdotool getdisplaygeometry; }
gui__display_sized() { [ "$(gui__display_size)" = "$GUI__DISPLAY_W $GUI__DISPLAY_H" ]; }

# The display's own window, given the display's size through the compositor.
gui__session_size_display() {
  local i id=""
  if command -v niri >/dev/null 2>&1; then
    for i in $(seq 50); do
      id=$(niri msg --json windows 2>/dev/null | python3 -I -c '
import json, sys
print(next((w["id"] for w in json.load(sys.stdin) if w.get("pid") == int(sys.argv[1])), ""))' "$GUI__XWAYLAND" 2>/dev/null)
      [ -z "$id" ] || break
      sleep 0.05
    done
  fi
  if [ -n "$id" ]; then
    niri msg action set-window-width --id "$id" "$GUI__DISPLAY_W" >/dev/null 2>&1
    niri msg action set-window-height --id "$id" "$GUI__DISPLAY_H" >/dev/null 2>&1
    for i in $(seq 40); do ! gui__display_sized || return 0; sleep 0.05; done
  fi
  gui__display_sized \
    || gui_log "the private display is $(gui__display_size | tr ' ' x), not ${GUI__DISPLAY_W}x$GUI__DISPLAY_H: resize its window before a screenshot"
}

# Starts the private session and points this shell at it. Once per run.
gui__private_start() {
  [ -z "$GUI_PRIVATE" ] || return 0
  GUI_PRIVATE=$(mktemp -d "${TMPDIR:-/tmp}/omriss-gui.XXXXXX") || exit 1
  mkdir -m 700 "$GUI_PRIVATE/rt"
  mkdir "$GUI_PRIVATE"/{home,services,config,data,cache,state}
  local s
  for s in "${GUI__SERVICES[@]}"; do
    # OMRISS_GUI_PORTAL=none: a session with no file-chooser portal, to see what a dialog that cannot
    # open does (RFC-089 §9.2.3). Everything else stays.
    if [ "${OMRISS_GUI_PORTAL:-}" = none ]; then
      case "$s" in org.freedesktop.portal.Desktop|org.freedesktop.impl.portal.*) continue ;; esac
    fi
    [ -f "/usr/share/dbus-1/services/$s.service" ] && ln -s "/usr/share/dbus-1/services/$s.service" "$GUI_PRIVATE/services/"
  done
  mkdir "$GUI_PRIVATE/config/xdg-desktop-portal"
  printf '[preferred]\ndefault=gtk\n' > "$GUI_PRIVATE/config/xdg-desktop-portal/portals.conf"
  cat > "$GUI_PRIVATE/bus.conf" <<XML
<busconfig>
  <type>session</type>
  <listen>unix:path=$GUI_PRIVATE/rt/bus</listen>
  <servicedir>$GUI_PRIVATE/services</servicedir>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
XML

  # The X server, on the display it finds free.
  local focused
  focused=$(gui__session_focus)
  : > "$GUI_PRIVATE/display"
  setsid Xwayland -displayfd 3 -geometry "${GUI__DISPLAY_W}x$GUI__DISPLAY_H" -shm -noreset -nolisten tcp \
    3>"$GUI_PRIVATE/display" >"$GUI_PRIVATE/xwayland.log" 2>&1 &
  GUI__XWAYLAND=$!
  gui_wait_until "the private X server" test -s "$GUI_PRIVATE/display"
  OMRISS_GUI_DISPLAY=":$(head -1 "$GUI_PRIVATE/display")"
  case "$OMRISS_GUI_DISPLAY" in
    ":${DISPLAY#:}"|:0|:1) gui_abort "not a private display: $OMRISS_GUI_DISPLAY" ;;
  esac
  export OMRISS_GUI_DISPLAY
  gui__session_give_focus_back "$focused"
  gui__session_size_display

  # From here on this shell, and everything it starts, is in the private session.
  unset WAYLAND_DISPLAY NIRI_SOCKET XMODIFIERS QT_IM_MODULE
  export DISPLAY="$OMRISS_GUI_DISPLAY" XDG_RUNTIME_DIR="$GUI_PRIVATE/rt" XDG_CURRENT_DESKTOP=private
  export DBUS_SESSION_BUS_ADDRESS="unix:path=$GUI_PRIVATE/rt/bus"
  # No input method unless asked for (below): the session's own must not be reached.
  export GTK_IM_MODULE=gtk-im-context-simple

  # The bus and what it starts get a HOME and XDG directories of their own.
  local private_env=(HOME="$GUI_PRIVATE/home" XDG_CONFIG_HOME="$GUI_PRIVATE/config"
    XDG_DATA_HOME="$GUI_PRIVATE/data" XDG_CACHE_HOME="$GUI_PRIVATE/cache" XDG_STATE_HOME="$GUI_PRIVATE/state")
  env "${private_env[@]}" setsid dbus-daemon --config-file="$GUI_PRIVATE/bus.conf" --nofork --nopidfile \
    >"$GUI_PRIVATE/dbus.log" 2>&1 &
  gui_wait_until "the private bus" test -S "$GUI_PRIVATE/rt/bus"
  # The accessibility bus's registry is normally started through systemd, which this
  # session has not: start the bus, then the registry.
  dbus-send --session --print-reply --dest=org.a11y.Bus /org/a11y/bus org.a11y.Bus.GetAddress \
    >"$GUI_PRIVATE/a11y.log" 2>&1 || gui_abort "no accessibility bus in the private session"
  : >"$GUI_PRIVATE/registry.log"
  env "${private_env[@]}" setsid "$(gui__atspi_registryd)" >"$GUI_PRIVATE/registry.log" 2>&1 &
  gui_wait_until "the accessibility registry" grep -q 'SpiRegistry daemon is running' "$GUI_PRIVATE/registry.log"
  if [ -n "${OMRISS_GUI_IM:-}" ]; then gui__private_input_method "${private_env[@]}"; fi
  gui_log "private session: display $OMRISS_GUI_DISPLAY, $GUI_PRIVATE"
}

# OMRISS_GUI_IM=mozc — an fcitx5 with Mozc of this session's own, on its bus and display,
# with its profile and Mozc's server and history under its HOME: nothing of the desktop's
# input method is reached (RFC-090 §8.2.5). Japanese input is on from the start.
gui__private_input_method() { # ENV=VALUE...
  [ "$OMRISS_GUI_IM" = mozc ] || gui_abort "OMRISS_GUI_IM must be 'mozc', not '$OMRISS_GUI_IM'"
  command -v fcitx5 >/dev/null 2>&1 && [ -f /usr/share/fcitx5/inputmethod/mozc.conf ] \
    || gui_abort "fcitx5 with Mozc is not installed (fcitx5, fcitx5-mozc, fcitx5-gtk)"
  mkdir -p "$GUI_PRIVATE/config/fcitx5"
  printf '%s\n' '[Groups/0]' 'Name=Default' 'Default Layout=us' 'DefaultIM=mozc' '' \
    '[Groups/0/Items/0]' 'Name=keyboard-us' '' '[Groups/0/Items/1]' 'Name=mozc' '' \
    '[GroupOrder]' '0=Default' > "$GUI_PRIVATE/config/fcitx5/profile"
  printf '[Behavior]\nActiveByDefault=True\n' > "$GUI_PRIVATE/config/fcitx5/config"
  env "$@" setsid fcitx5 --disable=wayland,waylandim,notificationitem,notifications,classicui \
    >"$GUI_PRIVATE/fcitx5.log" 2>&1 &
  gui_wait_until "the private input method" grep -q 'Loaded addon mozc' "$GUI_PRIVATE/fcitx5.log"
  export GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx
}

# The processes of this run's private session, found by their environment: nothing of any
# other session can match.
gui__private_pids() {
  local d p
  for d in /proc/[0-9]*; do
    p=${d#/proc/}
    [ "$p" != "$$" ] && [ "$p" != "$BASHPID" ] || continue
    if { tr '\0' '\n' < "$d/environ"; } 2>/dev/null | grep -qxF "XDG_RUNTIME_DIR=$GUI_PRIVATE/rt"; then
      printf '%s\n' "$p"
    fi
  done
}

gui__private_stop() {
  [ -n "$GUI_PRIVATE" ] || return 0
  local pids p
  pids=$(gui__private_pids)
  for p in $pids; do kill "$p" 2>/dev/null; done
  sleep 0.5
  for p in $(gui__private_pids); do kill -9 "$p" 2>/dev/null; done
  [ -z "$GUI__XWAYLAND" ] || kill "$GUI__XWAYLAND" 2>/dev/null
  findmnt -rn -o TARGET 2>/dev/null | grep -F "$GUI_PRIVATE/" | while read -r p; do fusermount3 -u "$p" 2>/dev/null; done
  case "$GUI_PRIVATE" in */omriss-gui.*) rm -rf --one-file-system "$GUI_PRIVATE" 2>/dev/null ;; esac
  GUI_PRIVATE=""
  GUI__XWAYLAND=""
}
