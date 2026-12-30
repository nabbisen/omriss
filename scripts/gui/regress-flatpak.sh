#!/usr/bin/env bash
# RFC-074 PR 2 (0.19.0 item 12): the gates of RFC-074 §7 inside the Flatpak sandbox, and what §8 says it does there,
# in the installed application, in a private session (and so on a CI runner as on a desktop).
#
#     bash scripts/gui/regress-flatpak.sh [render|forward|access|save|recent]...        (all five by default)
#
#   render   G1 and §8.2: the window draws its page (the UI goes over a loopback socket in a sandbox with no network), the
#            document opens from a path of the document portal (/run/user/UID/doc/ID/NAME), and the window is titled
#            by its name.
#   forward  G3: the desktop file Flatpak installed forwards a file as a path (`--file-forwarding ... @@ %f @@`), and the
#            Exec line, run as a file manager runs it, opens the file. Needs the run's runtime directory to be
#            /run/user/UID (Flatpak builds the paths it forwards from it): OMRISS_GUI_RUNTIME_DIR, as the CI makes it.
#   access   G5: the accessible tree holds what the native one does (scripts/gui/flatpak-a11y-expected.txt).
#            OMRISS_FLATPAK_A11Y=fails says the measured state is that it does not (the run then fails when it does, so
#            that a fixed gate is not forgotten); the default is holds.
#   save     G2: a save to a portal path keeps every byte: BOM, CRLF and Japanese text; one typed letter adds one byte and
#            Undo and a save bring the original back, byte for byte, on the host; and no temporary file is left behind.
#   recent   §8.1: a file opened through the portal is in Open recent at the next start of the application, opens from it,
#            and what the next start of the portal does to it is MEASURED and said.
#
# The application is the one installed by flatpak-builder --install (the user installation, or FLATPAK_USER_DIR). Prints a
# RESULT line per step; a step that fails aborts the run (a finding).
#
# Without the application's own window state to read (G5 fails), the page is judged by the window's title (the page sets
# it), by the pixels of the window (a blank page is one color), by the files on the host, and by what the application writes.
set -uo pipefail
export OMRISS_GUI_FLATPAK=1
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

APP=io.github.nabbisen.omriss
# The installation the application is in, named, because the application runs with another HOME (its data is the run's own).
: "${FLATPAK_USER_DIR:=$HOME/.local/share/flatpak}"; export FLATPAK_USER_DIR
cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(render forward images access save recent)

command -v flatpak >/dev/null 2>&1 || { echo "  ABORT: flatpak is not installed" >&2; exit 1; }
flatpak info "$APP" >/dev/null 2>&1 || { echo "  ABORT: $APP is not installed (flatpak-builder --install ...)" >&2; exit 1; }
command -v magick >/dev/null 2>&1 || command -v convert >/dev/null 2>&1 || { echo "  ABORT: ImageMagick is needed (import, magick)" >&2; exit 1; }
gui_init
W="$OMRISS_GUI_WORK/flatpak"
rm -rf "$W"; mkdir -p "$W/host"
UIDN=$(id -u)

result() { printf 'RESULT %-8s %-70s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; fp_shot "flatpak-FAIL-$1"; exit 1; }
colors() { magick "$1" -format '%k' info: 2>/dev/null || convert "$1" -format '%k' info:; }

# ── the processes of a sandbox are not visible as this harness' own ──────────────────────────────────────────────
# lib.sh finds a run's processes by their environment and the window by the process id; inside a sandbox both are another's.
# The one instance of this run is the one `flatpak ps` lists, and its window is the only one on the private display.
gui__process_count() { flatpak ps --columns=application 2>/dev/null | grep -cx "$APP" || true; }
gui__pids() { flatpak ps --columns=application 2>/dev/null | grep -x "$APP" || true; }
gui__omriss_windows() {
  local w g found=""
  for w in $(DISPLAY=$OMRISS_GUI_DISPLAY xdotool search --onlyvisible --name 'Omriss' 2>/dev/null); do
    g=$(DISPLAY=$OMRISS_GUI_DISPLAY xdotool getwindowgeometry "$w" | tail -1)
    case "$g" in *10x10*) ;; *) found="${found:+$found }$w" ;; esac
  done
  printf '%s' "$found"
}
# The application's own words and how it ended (task 033). What it writes to its standard error, and the exit status of what ran it, go to
# run.log of this run; the end of this script prints them (so that a CI run's log has them: sandbox-run.log). A window that never came and
# an application that died are then told apart: the first has no status, or one of 0; the second ends with "killed by signal 11".
# The harness's own stop is marked in the file, so that an end by that is not read as a crash.
FP_STATUS='s=$?; if [ "$s" -gt 128 ]; then echo "[exit status $s: killed by signal $((s - 128))]" >>"$0"; else echo "[exit status $s]" >>"$0"; fi'
gui__stop_ours() {
  if [ -f "$W/run.log" ] && [ "$(gui__process_count)" -gt 0 ] && ! grep -q '^\[exit status' "$W/run.log"; then
    echo "[the harness stops the application]" >>"$W/run.log"
  fi
  flatpak kill "$APP" >/dev/null 2>&1 || true; GUI_PID=""; GUI_X_WINDOW=""
}
fp_report_run_log() {
  [ -s "$W/run.log" ] || { echo "--- the application's standard error and exit status: none was written (it was never started) ---"; return 0; }
  local i
  for i in $(seq 30); do grep -q '^\[exit status' "$W/run.log" && break; sleep 0.2; done
  echo "--- the application's standard error and exit status (what ran it was: flatpak run, or the desktop file's Exec line) ---"
  tail -n 40 "$W/run.log"
  grep -q '^\[exit status' "$W/run.log" || echo "[no exit status: what ran it had not ended]"
  echo "--- end ---"
}
fp_exit() { gui__stop_ours; fp_report_run_log; gui__cleanup; }
trap 'fp_exit' EXIT

fp_config() { # settings.toml of the application's own: English, and what the case adds
  local dir="$GUI_PRIVATE/home/.var/app/$APP/config/omriss"
  mkdir -p "$dir"; printf 'language = "en"\n%s' "${1:-}" > "$dir/settings.toml"
}
fp_settings() { cat "$GUI_PRIVATE/home/.var/app/$APP/config/omriss/settings.toml" 2>/dev/null; }

# fp_export FILE — the path the sandbox sees for FILE: made by the document portal, not persistent, readable and writable by the application (what
# --file-forwarding does, with the path of the sandbox: the host's path of the portal's folder is that of THIS runtime directory).
fp_export() {
  local out id
  out=$(flatpak document-export --transient --allow-read --allow-write --app="$APP" "$1") || gui_abort "the document portal did not export $1: $out"
  id=$(basename "$(dirname "$out")")
  printf '/run/user/%s/doc/%s/%s' "$UIDN" "$id" "$(basename "$1")"
}

# fp_launch [ARGUMENT...] — the application, as the installed launcher runs it, in this private session.
fp_launch() {
  gui__no_process || gui_abort "an instance of $APP is already running"
  : >"$W/run.log"
  env -u WAYLAND_DISPLAY -u LC_ALL -u LC_MESSAGES -u LANGUAGE HOME="$GUI_PRIVATE/home" DISPLAY="$OMRISS_GUI_DISPLAY" \
    setsid bash -c '"$@" >"$0" 2>&1; '"$FP_STATUS" "$W/run.log" \
    flatpak run ${OMRISS_FLATPAK_RUN_ARGS:-} --env=GDK_BACKEND=x11 --env=LANG="$OMRISS_GUI_LANG" --env="GTK_THEME=Adwaita:$OMRISS_GUI_THEME" "$APP" "$@" &
  gui_wait_until "one window of $APP" gui__one_window
  # The window is named, not assumed: a window that is gone again, or two, is a finding with what the launcher said.
  gui_wait_until "the window of $APP is found" fp_window_found
  DISPLAY=$OMRISS_GUI_DISPLAY xdotool windowmove --sync "$GUI_X_WINDOW" 0 0
  gui_focus_window
}
fp_window_found() {
  local w; w=$(gui__omriss_windows)
  case "$w" in ""|*" "*) return 1 ;; esac
  GUI_X_WINDOW=$w
}
# The page is drawn: the window is titled by its document, and its pixels are not one color.
fp_shot() {
  rm -f "$OMRISS_GUI_EVIDENCE/$1.png"
  [ -n "$GUI_X_WINDOW" ] || return 0
  DISPLAY=$OMRISS_GUI_DISPLAY import -window "$GUI_X_WINDOW" "$OMRISS_GUI_EVIDENCE/$1.png" 2>/dev/null || true
}
# Never true from an old picture: the shot is taken again and must exist.
fp_drawn() { fp_shot "flatpak-now"; [ -s "$OMRISS_GUI_EVIDENCE/flatpak-now.png" ] && [ "$(colors "$OMRISS_GUI_EVIDENCE/flatpak-now.png")" -gt 50 ]; }
fp_title_is() { [ "$(gui_window_title)" = "$1" ]; }
fp_titled_by() { fp_title_is "$1 — Omriss"; }
# Stops this run's own document portal, the one started on this run's bus, found by its environment (the session's own, if there is
# one, is never touched), and lets the bus start it again at the next call: what a new login does.
fp_restart_portal() {
  local p stopped=0
  for p in $(gui__private_pids); do
    case "$(tr '\0' ' ' < "/proc/$p/cmdline" 2>/dev/null)" in
      *xdg-document-portal*) kill "$p" 2>/dev/null && stopped=1 ;;
    esac
  done
  [ "$stopped" = 1 ] || gui_abort "this run's document portal was not found"
  gui_wait_until "this run's document portal is gone" bash -c '! findmnt -rn "$1" >/dev/null 2>&1 || { fusermount3 -u "$1" 2>/dev/null; ! findmnt -rn "$1" >/dev/null 2>&1; }' _ "$GUI_RT/doc"
}
fp_quit() { gui__stop_ours; gui_wait_until "no instance of $APP" gui__no_process; }

host_doc() { # NAME CONTENT... — a file on the host, in a folder of its own
  mkdir -p "$W/host"; printf "$2" > "$W/host/$1"; printf '%s' "$W/host/$1"
}

for c in "${cases[@]}"; do
  CASE=$c
  rm -rf "$GUI_PRIVATE/home/.var" "$W/host"; mkdir -p "$W/host"
  fp_config
  case "$c" in
    render)
      file=$(host_doc notes.md '# One\n\nbody of the first section\n\n## Inside\n\nmore\n')
      shared=$(fp_export "$file")
      case "$shared" in /run/user/*/doc/*/notes.md) ;; *) fail "$c" "the portal's path" "$shared" ;; esac
      fp_launch "$shared"
      gui_wait_until "the window is titled by the document (the page is drawn and the file is open)" fp_titled_by notes.md
      gui_wait_until "the page is not blank" fp_drawn
      result "$c" "G1: the page draws in the sandbox with no network ($(colors "$OMRISS_GUI_EVIDENCE/flatpak-now.png") colors)" "pass"
      result "$c" "G3: the file opens from the portal's path $shared" "pass"
      cp "$OMRISS_GUI_EVIDENCE/flatpak-now.png" "$OMRISS_GUI_EVIDENCE/flatpak-render.png"
      # The sandbox is what the manifest says: the permissions and the environment of the running application.
      ctx=$(flatpak info --show-permissions "$APP" | tr '\n' ' ')
      case "$ctx" in
        *"shared=ipc;"*) ;; *) fail "$c" "the permissions" "$ctx" ;;
      esac
      case "$ctx" in *network*|*filesystems*|*session-bus*|*system-bus*) fail "$c" "the permissions" "more than the four: $ctx" ;; esac
      result "$c" "the running sandbox has no network, no filesystem and no bus name" "pass"
      fp_quit
      ;;
    forward)
      if [ "$GUI_RT" != "/run/user/$UIDN" ]; then
        result "$c" "G3: Flatpak's own forwarding of a file to the application" "skipped: this run's runtime directory is $GUI_RT, not /run/user/$UIDN, and Flatpak builds forwarded paths from it (OMRISS_GUI_RUNTIME_DIR)"
        continue
      fi
      exec_line=$(sed -n 's/^Exec=//p' "${FLATPAK_USER_DIR:-$HOME/.local/share/flatpak}/exports/share/applications/$APP.desktop" 2>/dev/null | head -1)
      [ -n "$exec_line" ] || exec_line=$(sed -n 's/^Exec=//p' "/var/lib/flatpak/exports/share/applications/$APP.desktop" | head -1)
      case "$exec_line" in *"--file-forwarding $APP @@ %f @@") ;; *) fail "$c" "the installed Exec line" "$exec_line" ;; esac
      result "$c" "the installed desktop file forwards a file as a path: ...--file-forwarding $APP @@ %f @@" "pass"
      file=$(host_doc notes.md '# One\n\nbody of the first section\n')
      # Run as a file manager runs it: the Exec line with the file for %f.
      : >"$W/run.log"
      env -u WAYLAND_DISPLAY HOME="$GUI_PRIVATE/home" DISPLAY="$OMRISS_GUI_DISPLAY" \
        setsid bash -c 'bash -c "$1" >"$0" 2>&1; '"$FP_STATUS" "$W/run.log" "${exec_line//%f/$file}" &
      gui_wait_until "one window of $APP" gui__one_window
      GUI_X_WINDOW=$(gui__omriss_windows)
      gui_wait_until "the window is titled by the document" fp_titled_by notes.md
      result "$c" "G3: 'Open With' from outside the sandbox opens the file" "pass"
      fp_quit
      ;;
    images)
      # RFC-074 §8.3, as EVIDENCE and not a gate: the sandbox's accessible tree is empty (G5), so what the Preview says cannot be read
      # here; the keys reach the window, and the screenshot is kept to be looked at. (The wording and the missing button are tested
      # in the components' level-1 tests, and /.flatpak-info's reading in sandbox.rs.)
      file=$(host_doc images.md '# One\n\nbefore ![an http image](http://127.0.0.1:9/a.png) and ![another](https://127.0.0.1:9/b.png) after\n')
      fp_launch "$(fp_export "$file")"
      gui_wait_until "the document is open" fp_titled_by images.md
      sleep 1
      gui_key ctrl+shift+p; sleep 3
      gui_wait_until "the page is not blank" fp_drawn
      cp "$OMRISS_GUI_EVIDENCE/flatpak-now.png" "$OMRISS_GUI_EVIDENCE/flatpak-preview-no-network.png"
      result "$c" "§8.3 evidence: the Preview with remote images, in a sandbox with no network (flatpak-preview-no-network.png)" "pass"
      fp_quit
      ;;
    access)
      file=$(host_doc notes.md '# One\n\nbody of the first section\n\n## Inside\n\nmore\n')
      fp_launch "$(fp_export "$file")"
      gui_wait_until "the document is open" fp_titled_by notes.md
      sleep 2
      tree=$(gui_tree 2>/dev/null) || tree=""
      nodes=$(grep -c . <<<"$tree")
      missing=$(grep -v '^#' "$GUI_DIR/flatpak-a11y-expected.txt" | while IFS= read -r want; do grep -qF -- "$want" <<<"$tree" || printf '%s\n' "$want"; done)
      have=$(grep -vc '^#' "$GUI_DIR/flatpak-a11y-expected.txt")
      editable=$(grep -F "[entry] 'Edit section text'" <<<"$tree" | grep -c 'editable,focusable' || true)
      expect=${OMRISS_FLATPAK_A11Y:-holds}
      if [ -z "$missing" ] && [ "$editable" -ge 1 ]; then
        [ "$expect" = holds ] || fail "$c" "G5 holds now" "the tree holds all $have nodes and the editable entry: set OMRISS_FLATPAK_A11Y=holds (the gate was expected to fail)"
        result "$c" "G5: the accessible tree holds the $have nodes of the native tree, and the entry is editable and focusable" "pass"
      else
        n=$(grep -c . <<<"$missing")
        [ "$expect" = fails ] || fail "$c" "G5" "the tree has $nodes lines and lacks $n of the $have expected nodes, e.g. $(head -3 <<<"$missing" | tr '\n' ' ')"
        result "$c" "G5 does NOT hold (expected, OMRISS_FLATPAK_A11Y=fails): $nodes lines in the tree, $n of $have nodes missing" "pass"
      fi
      fp_quit
      ;;
    save)
      # BOM, CRLF and Japanese text: the bytes a careless save changes.
      file=$(host_doc notes.md '\xef\xbb\xbf# One\r\n\r\nbody of the first section \xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e\r\n\r\n## Inside\r\n\r\nmore\r\n')
      original=$(gui_sha "$file")
      fp_launch "$(fp_export "$file")"
      gui_wait_until "the document is open" fp_titled_by notes.md
      gui_wait_until "the page is not blank" fp_drawn
      sleep 1.5
      # The keyboard is in the body of the first section: a document opens in the Writing Area.
      gui_key X; sleep 0.5
      gui_key ctrl+s
      gui_wait_until "the file on the host has changed" bash -c '[ "$(sha256sum "$1" | cut -d" " -f1)" != "$2" ]' _ "$file" "$original"
      sleep 1
      python3 -I - "$file" "$W/host/original.md" <<'PY' || fail "$c" "the saved bytes" "see above"
import sys
saved = open(sys.argv[1], "rb").read()
original = b"\xef\xbb\xbf# One\r\n\r\nbody of the first section \xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e\r\n\r\n## Inside\r\n\r\nmore\r\n"
# The letter is typed at the end of the section's text, which ends with its blank line: it stands on a line of its own, and that line ends as every
# line of the file does (CRLF). Nothing else changes: not the BOM, not a line ending, not the Japanese text.
added = b"X\r\n"
if len(saved) != len(original) + len(added) or saved.count(b"X") != 1:
    print("saved %d bytes, expected %d; X occurs %d times: %r" % (len(saved), len(original) + len(added), saved.count(b"X"), saved), file=sys.stderr); sys.exit(1)
if saved.replace(added, b"", 1) != original:
    print("the saved file is not the original with the typed line added: %r" % saved, file=sys.stderr); sys.exit(1)
if not saved.startswith(b"\xef\xbb\xbf") or saved.replace(b"\r\n", b"").count(b"\n") != 0:
    print("the BOM or the line endings changed", file=sys.stderr); sys.exit(1)
PY
      result "$c" "G2: a save through the portal's path keeps every byte (BOM, CRLF, Japanese) and adds exactly the line typed" "pass"
      gui_key ctrl+z; sleep 0.5
      gui_key ctrl+s
      gui_wait_until "the file on the host is the original again" bash -c '[ "$(sha256sum "$1" | cut -d" " -f1)" = "$2" ]' _ "$file" "$original"
      result "$c" "G2: Undo and a save bring back the original bytes (sha256 $original)" "pass"
      left=$(ls -A "$W/host" | grep -vx notes.md || true)
      [ -z "$left" ] || fail "$c" "temporary files" "left beside the document: $left"
      result "$c" "no temporary file is left in the document's folder on the host" "pass"
      fp_quit
      ;;
    recent)
      file=$(host_doc notes.md '# One\n\nbody of the first section\n')
      shared=$(fp_export "$file")
      fp_launch "$shared"
      gui_wait_until "the document is open" fp_titled_by notes.md
      sleep 1
      fp_quit
      list=$(fp_settings)
      grep -qF "$shared" <<<"$list" || fail "$c" "the recent file" "settings.toml has not got $shared: $list"
      result "$c" "the file opened through the portal is in the recent files, by the portal's path" "pass"
      # The next start of the application, the portal still running: Open recent opens it.
      fp_launch
      gui_wait_until "the welcome page" fp_drawn
      sleep 1
      DISPLAY=$OMRISS_GUI_DISPLAY xdotool mousemove --window "$GUI_X_WINDOW" 168 24 click 1; sleep 1
      gui_key Return
      sleep 2
      title=$(gui_window_title)
      if [ "$title" = "notes.md — Omriss" ]; then
        result "$c" "MEASURED: after a restart of the application, the portal running, the entry opens" "pass: opened"
      else
        fp_shot "flatpak-recent-same-portal"
        fail "$c" "the entry after a restart of the application" "the window is '$title'"
      fi
      fp_quit
      # The next start of the portal (a new session): a transient export does not survive it. The entry is kept, and says so.
      fp_restart_portal
      fp_launch
      gui_wait_until "the welcome page" fp_drawn
      sleep 1
      DISPLAY=$OMRISS_GUI_DISPLAY xdotool mousemove --window "$GUI_X_WINDOW" 168 24 click 1; sleep 1
      fp_shot "flatpak-recent-after-portal"
      gui_key Return
      sleep 2
      title=$(gui_window_title)
      fp_shot "flatpak-recent-after-portal-opened"
      result "$c" "MEASURED: after the portal's next start, choosing the entry gives a window titled '$title'" "recorded in the evidence screenshots flatpak-recent-after-portal*.png"
      fp_quit
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
