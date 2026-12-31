# Sourced by scripts that need a real Orca (RFC-080 section 15.11): Orca speaks into a FILE, $OMRISS_SPOKEN_LOG, and makes no sound.
#
#   silent_watch_start    FIRST, before gui_init: a read-only `pactl subscribe` of the OWNER's audio server (the private session cannot reach it)
#   gui_init              the harness's private session: its own session bus, accessibility bus and registry, display
#   silent_speech_start   a speech-dispatcher of the stack's own whose output module writes the text to the file; audio is the null driver
#   silent_orca_start DEBUG_FILE      a real Orca on that, with settings of its own (never the owner's)
#   ... silent_orca_stop, silent_report (the barriers and the proof: no sound stream of ours reached the owner's audio server)
#
# Silence does not rest on one thing: the private runtime directory holds no audio socket; PULSE_SERVER and PIPEWIRE_REMOTE name nothing; ALSA's
# default is the null device; libao's is the null driver; speech-dispatcher's module is `sd_generic` running `printf` into the file.

export OMRISS_SILENT_MARK="omriss-silent-$$"

silent_watch_start() {
  command -v pactl >/dev/null 2>&1 || return 0
  SILENT_WATCH_LOG=$(mktemp)
  ( pactl subscribe | while read -r ev; do
      echo "$ev"
      case "$ev" in *"'new' on sink-input #"*)
        local id="${ev##*#}" blk pid
        blk=$(pactl list sink-inputs | awk -v id="$id" '$0=="Sink Input #"id{f=1;next} /^Sink Input #/{f=0} f')
        pid=$(echo "$blk" | grep -o 'application.process.id = "[0-9]*"' | grep -o '[0-9]*' | head -1)
        if [ -z "$pid" ] || [ ! -r "/proc/$pid/environ" ]; then echo "  ATTRIBUTION: unknown (stream #$id)"
        elif tr '\0' '\n' < "/proc/$pid/environ" 2>/dev/null | grep -qx "OMRISS_SILENT_MARK=$OMRISS_SILENT_MARK"; then echo "  ATTRIBUTION: MINE pid=$pid"
        else echo "  ATTRIBUTION: not mine pid=$pid"; fi;;
      esac
    done ) > "$SILENT_WATCH_LOG" 2>&1 &
  SILENT_WATCH_PID=$!
}

silent_speech_start() {
  local d="$OMRISS_GUI_WORK/silent"
  rm -rf "$d"; mkdir -p "$d"/{home,config/speech-dispatcher/modules,logs,rt}
  OMRISS_SILENT_DIR="$d"
  OMRISS_SPOKEN_LOG="$d/spoken.log"; : > "$OMRISS_SPOKEN_LOG"
  export OMRISS_SILENT_DIR OMRISS_SPOKEN_LOG
  printf "pcm.!default { type null }\nctl.!default { type null }\n" > "$d/asound.conf"
  echo "default_driver=null" > "$d/home/.libao"
  printf '%s\n' 'LogLevel 3' "LogDir \"$d/logs\"" 'AudioOutputMethod "libao"' 'DefaultModule file-generic' \
    'AddModule "file-generic" "sd_generic" "file-generic.conf"' > "$d/config/speech-dispatcher/speechd.conf"
  cat > "$d/config/speech-dispatcher/modules/file-generic.conf" <<CONF
GenericExecuteSynth "printf %s \\'\$DATA\\' >> $OMRISS_SPOKEN_LOG && echo >> $OMRISS_SPOKEN_LOG"
GenericCmdDependency "printf"
GenericSoundIconFolder "/usr/share/sounds/sound-icons/"
GenericStripPunctChars  "[]"
AddVoice "en" "MALE1" "x"
DefaultVoice "x"
GenericDefaultCharset "utf-8"
GenericRateAdd 0
GenericPitchAdd 0
GenericRateMultiply 1
GenericPitchMultiply 1
CONF
  # The socket path is limited to 108 bytes: the private runtime directory's is short.
  SILENT_SOCK="$GUI_RT/speechd.sock"
  env HOME="$d/home" XDG_CONFIG_HOME="$d/config" ALSA_CONFIG_PATH="$d/asound.conf" PULSE_SERVER="unix:$d/no-such-pulse" \
      PIPEWIRE_REMOTE="$d/no-such-pipewire" \
      speech-dispatcher -s -C "$d/config/speech-dispatcher" -L "$d/logs" -l 3 -t 0 -S "$SILENT_SOCK" -c unix_socket > "$d/logs/speechd.out" 2>&1 &
  SILENT_SPD=$!
  local i
  for i in $(seq 40); do [ -S "$SILENT_SOCK" ] && break; sleep 0.25; done
  [ -S "$SILENT_SOCK" ] || gui_abort "the stack's speech-dispatcher did not start (see $d/logs/speechd.out)"
  export SPEECHD_ADDRESS="unix_socket:$SILENT_SOCK"
}

silent_orca_start() {   # silent_orca_start DEBUG_FILE
  local d="$OMRISS_SILENT_DIR"
  [ -n "$d" ] || gui_abort "silent_speech_start first"
  mkdir -p "$d/home/.config" "$d/home/.local/share" "$d/home/.cache"
  env -u WAYLAND_DISPLAY DISPLAY="$OMRISS_GUI_DISPLAY" HOME="$d/home" XDG_CONFIG_HOME="$d/home/.config" XDG_DATA_HOME="$d/home/.local/share" \
      XDG_CACHE_HOME="$d/home/.cache" GDK_BACKEND=x11 ALSA_CONFIG_PATH="$d/asound.conf" PULSE_SERVER="unix:$d/no-such-pulse" \
      PIPEWIRE_REMOTE="$d/no-such-pipewire" GSETTINGS_BACKEND=memory \
      orca --debug-file="$1" > "$d/logs/orca.out" 2>&1 &
  SILENT_ORCA_PID=$!
  local i
  for i in $(seq 80); do grep -q "Screen reader on" "$1" 2>/dev/null && break; sleep 0.5; done
  grep -q "Screen reader on" "$1" 2>/dev/null || { head -5 "$d/logs/orca.out"; gui_abort "Orca did not start (see $d/logs/orca.out)"; }
}

silent_orca_stop() {
  [ -z "${SILENT_ORCA_PID:-}" ] || { kill "$SILENT_ORCA_PID" 2>/dev/null; wait "$SILENT_ORCA_PID" 2>/dev/null; }
  SILENT_ORCA_PID=""
  [ -z "${SILENT_SPD:-}" ] || { kill "$SILENT_SPD" 2>/dev/null; wait "$SILENT_SPD" 2>/dev/null; }
  SILENT_SPD=""
}

silent_report() {
  local pactl="no pactl, nothing to compare"
  if command -v pactl >/dev/null 2>&1; then
    if PULSE_SERVER="unix:$OMRISS_SILENT_DIR/no-such-pulse" XDG_RUNTIME_DIR="$GUI_RT" pactl info >/dev/null 2>&1; then pactl="BROKEN: pactl reached an audio server"; else pactl="holds (the stack's pactl cannot connect)"; fi
  fi
  sleep 1
  [ -z "${SILENT_WATCH_PID:-}" ] || { pkill -P "$SILENT_WATCH_PID" 2>/dev/null; kill "$SILENT_WATCH_PID" 2>/dev/null; wait "$SILENT_WATCH_PID" 2>/dev/null; }
  local mine=0
  [ -z "${SILENT_WATCH_LOG:-}" ] || mine=$(grep -c 'ATTRIBUTION: MINE' "$SILENT_WATCH_LOG")
  printf 'SILENT barrier pactl: %s\nSILENT sound streams of this stack on the owner'"'"'s audio server: %s\n' "$pactl" "$mine"
  [ -z "${SILENT_WATCH_LOG:-}" ] || rm -f "$SILENT_WATCH_LOG"
  if [ "$mine" = 0 ] && [ "${pactl%%:*}" != BROKEN ]; then echo "SILENT proven"; else echo "SILENT NOT PROVEN"; fi
}
