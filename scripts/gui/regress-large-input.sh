#!/usr/bin/env bash
# RFC-088 §7: what is typed into a large text area reaches omriss and the file.
#
#     bash scripts/gui/regress-large-input.sh [SIZE_MB...]      default: 1 5
#
# For each size, in both text areas that hold a whole text (the plain file text of
# the raw editor, and a section's own text area in the Writing Area): open a file
# whose text has no letter "x", type one "x" with a real keystroke, Ctrl+S, and
# require that the file on disk has exactly one "x".
#
# Before RFC-088, the Dioxus desktop interpreter lost the `input` event of any text
# area above about 624 KB of text (Task 030): the "x" showed in the box, Save wrote
# the old bytes, and the status said "Saved". This is the scenario that fails on
# that build and passes on the patched one. The sizes are above that limit on
# purpose; 1 MB is the nearest round number over it, 5 MB shows it is not an edge.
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
mb, path = int(sys.argv[1]), sys.argv[2]
line = "lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor.\n"
assert "x" not in line
target = mb * 1024 * 1024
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
size_between() { local s; s=$(stat -c %s "$1"); [ "$s" -ge "$2" ] && [ "$s" -le "$3" ]; }

# run_case MB MODE — MODE is raw or section.
run_case() {
  local mb=$1 mode=$2 file="$OMRISS_GUI_WORK/large-$1mb-$2.md"
  echo "== $mb MB, $mode"
  make_fixture "$mb" "$file"
  gui_check "the fixture has no \"x\"" x_count_is "$file" 0
  local size_before; size_before=$(stat -c %s "$file")
  gui_log "file: $size_before bytes"

  gui_launch "$file"
  case "$mode" in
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
  gui_key ctrl+s
  gui_wait_until "the typed character is in the saved file (it is lost if the input event never arrives)" \
    x_count_is "$file" 1
  # The character, and at most a separator the editor adds.
  gui_check "the file is $size_before + 1 or 2 bytes" size_between "$file" $((size_before + 1)) $((size_before + 2))
  gui_log "ok: exactly one \"x\" in the file ($size_before -> $(stat -c %s "$file") bytes)"
  gui_quit
}

for mb in "${sizes[@]}"; do
  run_case "$mb" raw
  run_case "$mb" section
done
echo "ok: typing reached the file in every case"
