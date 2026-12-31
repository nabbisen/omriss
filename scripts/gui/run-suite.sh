#!/usr/bin/env bash
# The GUI suite, one script at a time (never two at once: they share a display and the keyboard), and what it met
# (RFC-090 §24): for every script its exit status, its time and **how many engine chords it pressed and how many of those
# the engine took without acting**, then the totals. That count, kept from run to run, is the evidence RFC-081 §12.3's
# Sticky Keys lead needs (RFC-090 §22).
#
#     bash scripts/gui/run-suite.sh [OUT_DIR] [NAME...]
#
# NAME... runs only those (the names in the table below); without, all. The scripts that need a scratch build run on the
# one named by the variable, and are **skipped, and said to be**, when it is not set:
#     OMRISS_SUITE_ENGINE_UNDO_BIN   build-engine-undo.sh OUT_DIR                 -> OUT_DIR/omriss   (engine-undo)
#     OMRISS_SUITE_LATE_INJECT_BIN   build-late-typing.sh OUT_DIR                 -> OUT_DIR/omriss   (late-inject)
#     OMRISS_SUITE_LATE_DELAY_BIN    build-late-typing.sh --delay 2500 OUT_DIR    -> OUT_DIR/omriss   (late-delay)
#     OMRISS_SUITE_SAVE_BIN          build-late-typing.sh --slow-save 2000 --ticker OUT_DIR -> OUT_DIR/omriss (save)
# Every other script runs on OMRISS_BIN (target/release/omriss by default). Each script's output is OUT_DIR/NAME.out and
# the chord log is OUT_DIR/chord-log (`LABEL PID ok|miss KEY`, one line a press). Exit status: 0 when every script that ran
# passed. A script that needs the harness's chord, and is red because of one, is red here too: the count says why.
set -uo pipefail
dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$dir/../.." && pwd)
out=${1:-$repo/.git-exclude/tmp/gui/suite-$(date +%Y%m%d-%H%M%S)}
shift || true
mkdir -p "$out"
export OMRISS_GUI_CHORD_LOG="$out/chord-log"
: >"$OMRISS_GUI_CHORD_LOG"

# NAME|script|build variable (empty: OMRISS_BIN)|extra environment
table='selftest|selftest.sh||
reduced-run|reduced-run.sh||
chords|regress-chords.sh||
clarity|regress-clarity.sh||
colors|regress-colors.sh||
commands|regress-commands.sh||
hints|regress-hints.sh||
icons|regress-icons.sh||
keys|regress-keys.sh||
map-move|regress-map-move.sh||
map-drop|regress-map-drop.sh||
map-panel|regress-map-panel.sh||
messages|regress-messages.sh||
announce|regress-announce.sh||
speak|regress-speak.sh||
open-recent|regress-open-recent.sh||
quick-actions|regress-quick-actions.sh||
second-launch|regress-second-launch.sh||
settings|regress-settings.sh||
text-size|regress-text-size.sh||
sizes|regress-sizes.sh||
writing|regress-writing.sh||
remote-images|regress-remote-images.sh||
large-input|regress-large-input.sh||
input-method|regress-input-method.sh||
engine-undo|regress-engine-undo.sh|OMRISS_SUITE_ENGINE_UNDO_BIN|
late-inject|regress-late-typing.sh|OMRISS_SUITE_LATE_INJECT_BIN|
late-delay|regress-late-typing.sh|OMRISS_SUITE_LATE_DELAY_BIN|OMRISS_LATE=delay
save|regress-save.sh|OMRISS_SUITE_SAVE_BIN|'

bash "$dir/check-chord-policy.sh" || exit 1

want=("$@")
wanted() { [ "${#want[@]}" -eq 0 ] && return 0; local w; for w in "${want[@]}"; do [ "$w" = "$1" ] && return 0; done; return 1; }

printf '%-15s %-8s %-7s %s\n' script result seconds "chords (pressed / missed)" | tee "$out/summary"
failed=0 ran=0
while IFS='|' read -r name script var extra; do
  wanted "$name" || continue
  bin=${OMRISS_BIN:-}
  if [ -n "$var" ]; then
    bin=${!var:-}
    if [ -z "$bin" ]; then printf '%-15s %-8s %-7s %s\n' "$name" skipped - "set $var" | tee -a "$out/summary"; continue; fi
  fi
  start=$SECONDS
  # shellcheck disable=SC2086
  env ${bin:+OMRISS_BIN="$bin"} OMRISS_GUI_CHORD_LABEL="$name" $extra bash "$dir/$script" >"$out/$name.out" 2>&1 </dev/null
  rc=$?
  ran=$((ran + 1))
  [ "$rc" -eq 0 ] || failed=$((failed + 1))
  pressed=$(awk -v n="$name" '$1 == n' "$OMRISS_GUI_CHORD_LOG" | wc -l)
  missed=$(awk -v n="$name" '$1 == n && $3 == "miss"' "$OMRISS_GUI_CHORD_LOG" | wc -l)
  printf '%-15s %-8s %-7s %s / %s\n' "$name" "$([ "$rc" -eq 0 ] && echo ok || echo "RED($rc)")" "$((SECONDS - start))" "$pressed" "$missed" | tee -a "$out/summary"
done <<<"$table"

pressed=$(wc -l <"$OMRISS_GUI_CHORD_LOG")
missed=$(awk '$3 == "miss"' "$OMRISS_GUI_CHORD_LOG" | wc -l)
printf '%s\n' "ran $ran, red $failed; engine chords pressed $pressed, taken without effect $missed" | tee -a "$out/summary"
if [ "$missed" -ne 0 ]; then
  { echo "the misses, script and key:"; awk '$3 == "miss" { print $1, $4 }' "$OMRISS_GUI_CHORD_LOG" | sort | uniq -c; } | tee -a "$out/summary"
fi
[ "$failed" -eq 0 ]
