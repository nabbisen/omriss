#!/usr/bin/env bash
# RFC-088 §7: what is typed into a large text area reaches omriss and the file.
#
#     bash scripts/gui/regress-large-input.sh [SIZE_MB...]      default: 1 5
#     OMRISS_EXPECT=refused bash scripts/gui/regress-large-input.sh 1
#
# For each size, in a section's own text area (the Writing Area): open a file whose text has
# no letter "x", type one "x" with a real keystroke, Ctrl+S, and require that the file on disk
# has exactly one "x". The plain file text editor is tried once, at 0.9 MB: above 1 MB it is
# read-only (RFC-068 §12, §14), so a larger one is checked for the reason it gives instead:
# no Edit button and the words "too large to edit here", and nothing typed anywhere.
#
# Before RFC-088, the Dioxus desktop interpreter lost the `input` event of any text
# area above about 624 KB of text (Task 030): the "x" showed in the box, Save wrote
# the old bytes, and the status said "Saved". This is the scenario that fails on
# that build and passes on the patched one. The sizes are above that limit on
# purpose; 1 MB is the nearest round number over it, 5 MB shows it is not an edge, and
# the plain file text's 0.9 MB is the largest round size it still lets you edit.
#
# RFC-088's guard (PR 2) is proved with the same script on scratch builds in which events ARE
# lost (the vendored patch put back), so that nothing but the guard can bring the "x" to the file:
#   - default: the guard recovers the typed text and Save goes on: the file has the "x".
#   - OMRISS_EXPECT=refused, on a build where the read-back is made to fail as well: Save is
#     refused with the message, the file is untouched, and the status never says "Saved".
#
# Real keystrokes, not a dispatched event: nothing in the product exists for the
# test, and the whole path from the key to the file is covered. Task 030's
# in-page driver remains the way to put an event on the exact edge.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

sizes=("$@"); [ "${#sizes[@]}" -gt 0 ] || sizes=(1 5)
# A 5 MB text area is slow to type into and slow to read back through the
# accessibility tree: wait longer than the harness's default for each step.
export OMRISS_GUI_TIMEOUT=${OMRISS_GUI_TIMEOUT:-180}

gui_init

# make_fixture MB FILE — one section, MB megabytes of ASCII text with no "x".
make_fixture() {
  python3 -I - "$1" "$2" <<'PY'
import sys
mb, path = float(sys.argv[1]), sys.argv[2]
line = "lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.\n"
assert "x" not in line
target = int(mb * 1024 * 1024)
with open(path, "w", encoding="utf-8", newline="") as f:
    f.write("# Large input\n\n")
    n = 0
    while n < target:
        f.write(line)
        n += len(line)
PY
}

count_x() { python3 -I -c 'import sys; print(open(sys.argv[1], encoding="utf-8").read().count("x"))' "$1"; }
# x_count_is FILE N — a function, so that gui_wait_until reads the file on every poll.
x_count_is() { [ "$(count_x "$1")" = "$2" ]; }
# The words the application uses for a saved document: the status line, and the Writing Area's footer.
not_saved() { ! gui_tree_has "text='Saved'"; }
not_editable() { ! gui_text button 'Edit' >/dev/null 2>&1; }
size_between() { local s; s=$(stat -c %s "$1"); [ "$s" -ge "$2" ] && [ "$s" -le "$3" ]; }

# The plain file text is editable up to 1,000,000 bytes (RFC-068 §14); 0.9 MB is 943,718 of them,
# above the 624 KB at which the lost input began and below the limit.
RAW_EDIT_MB=0.9

# run_case MB MODE — MODE is raw (typing in the plain file text, at RAW_EDIT_MB whatever MB is),
# section (typing in a section's text area) or raw-limit (a plain file text above the editing limit:
# read-only, with the reason, and no Edit button).
run_case() {
  local mb=$1 mode=$2
  [ "$mode" != raw ] || mb=$RAW_EDIT_MB
  local file="$OMRISS_GUI_WORK/large-${mb}mb-$mode.md"
  echo "== $mb MB, $mode"
  make_fixture "$mb" "$file"
  gui_check "the fixture has no \"x\"" x_count_is "$file" 0
  local size_before; size_before=$(stat -c %s "$file")
  gui_log "file: $size_before bytes"

  gui_launch "$file"
  case "$mode" in
    raw-limit)
      gui_key ctrl+grave
      gui_wait_until "the reason there is no Edit button" gui_tree_has "too large to edit here"
      gui_check "there is no Edit button above the limit" not_editable
      gui_log "ok: above the editing limit the plain file text is read-only, with its reason"
      gui_quit
      return
      ;;
    raw)
      gui_key ctrl+grave
      gui_wait_until "the Edit button" gui_text button 'Edit'
      gui_press button 'Edit'
      gui_wait_until "the plain file text editor is open" gui_tree_has "Edit the file text"
      gui_focus_node entry 'Edit the file text'
      ;;
    section)
      # The file opens with its first section focused: its text area is the Writing Area.
      gui_wait_until "the section's text area is open" gui_tree_has "Edit section text"
      gui_focus_node entry 'Edit section text'
      ;;
  esac

  gui_key x
  local t0=$SECONDS
  gui_key ctrl+s
  if [ "${OMRISS_EXPECT:-saved}" = refused ]; then
    gui_wait_until "the refusal is in the status bar" gui_tree_has "has not reached omriss"
    gui_log "the message appeared $((SECONDS - t0)) s after Ctrl+S"
    gui_check "nothing on screen says Saved" not_saved
    # Give a wrongly started save its chance to write, then look at the file.
    sleep 5
    gui_check "the file is untouched" x_count_is "$file" 0
    gui_check "its size is unchanged" size_between "$file" "$size_before" "$size_before"
    gui_log "ok: refused, with the message; nothing was written"
    gui_quit
    return
  fi
  gui_wait_until "the typed character is in the saved file (it is lost if the input event never arrives)" \
    x_count_is "$file" 1
  # The character, and at most a separator the editor adds.
  gui_check "the file is $size_before + 1 or 2 bytes" size_between "$file" $((size_before + 1)) $((size_before + 2))
  gui_log "ok: exactly one \"x\" in the file ($size_before -> $(stat -c %s "$file") bytes)"
  gui_quit
}

# OMRISS_ONLY=raw|section runs one of the two, for narrowing a failure down.
[ "${OMRISS_ONLY:-raw}" = section ] || run_case "$RAW_EDIT_MB" raw
for mb in "${sizes[@]}"; do
  [ "${OMRISS_ONLY:-section}" = raw ] || run_case "$mb" section
  # A plain file text above the limit is not typed into: it says why it cannot be.
  if [ "${OMRISS_ONLY:-section}" != raw ] && [ "${OMRISS_EXPECT:-saved}" != refused ] \
     && python3 -I -c 'import sys; sys.exit(0 if float(sys.argv[1]) * 1024 * 1024 > 1000000 else 1)' "$mb"; then
    run_case "$mb" raw-limit
  fi
done
if [ "${OMRISS_EXPECT:-saved}" = refused ]; then
  echo "ok: every case was refused, and nothing was written"
else
  echo "ok: typing reached the file in every case"
fi
