#!/usr/bin/env bash
# RFC-090 §23, decision 2 (0.20.0 item 1): every engine chord the harness sends is checked for its effect, in `gui_key`
# and everywhere else a script sends one, and a chord that did nothing fails the test at that key, with the chord named.
#
#     bash scripts/gui/regress-chords.sh                                   a build as it is: the chords have their effect
#     OMRISS_BIN=$HOME/.cache/omriss-drop/omriss bash scripts/gui/regress-chords.sh
#                       a build from `build-late-typing.sh --drop-ctrl-end OUT_DIR`: the page takes the first Ctrl+End and does
#                       nothing with it, so this script must stop AT that chord, naming it (the red proof; exit status 1)
#
# The three checks are read through the page's accessibility tree, as `gui_caret` reads a caret (atspi_chord.py):
#   Ctrl+A      the selection covers the field          Ctrl+End    the caret is at the end         Ctrl+Home   at the start
# A second part shows that each check *can* fail on the real tree: the state a chord should have left is checked right after
# another chord left the opposite one, with no key sent. The check says so, and says why.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init
# The subject of this script is the chord: one miss is a red, in `gui_key` and in `gui_type_into` (RFC-090 §24). Every other
# script presses a chord again, at most three times (`gui_key_retry`), and counts each miss.
export GUI_STRICT_CHORDS=1

md="$OMRISS_GUI_WORK/chords.md"
printf '# One\n\nalpha beta\ngamma delta\n\n# Two\n\nepsilon\n' > "$md"
json="$OMRISS_GUI_WORK/chords.json"
printf '{\n  "version": 1.50\n}\n' > "$json"

# says WORDS — what the last check said contains WORDS
says() { case "$GUI_CHORD_SAYS" in *"$1"*) return 0 ;; *) return 1 ;; esac; }
# it_fails KEY WORDS — the check of KEY, with no key sent, finds no effect, and says WORDS
it_fails() {
  if gui__chord_check "$1" 1; then gui_abort "the check of $1 passed where it had to fail: $GUI_CHORD_SAYS"; fi
  says "$2" || gui_abort "the check of $1 failed, but not with '$2': $GUI_CHORD_SAYS"
  gui_log "ok: the check of $1 fails where it must: $GUI_CHORD_SAYS"
}
it_passes() { gui__chord_check "$1" 1 || gui_abort "the check of $1 failed where it had to pass: $GUI_CHORD_SAYS"; gui_log "ok: the check of $1 passes: $GUI_CHORD_SAYS"; }

echo "== 1. a section's text: Ctrl+A, Ctrl+End and Ctrl+Home, each checked at its key"
gui_launch "$md" >/dev/null
gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
sleep 1
gui_focus_node entry 'Edit section text'; sleep 0.3
gui_log "the caret before the first chord: $(gui_caret entry 'Edit section text')"
# Each chord is sent from a state in which it has a visible effect: a key that did nothing must not pass because the caret
# was there already (Ctrl+A leaves it at the end, so Ctrl+End is not sent just after it).
gui_key ctrl+Home                  # (the caret starts at the end: Ctrl+End would show nothing from there)
gui_key ctrl+End                   # on a --drop-ctrl-end build: aborts here, naming the chord
gui_key ctrl+a                     # aborts here, naming the chord, if the selection does not cover the field
gui_key ctrl+Home
gui_key --delay 40 ctrl+End x      # a chord among other keys is checked where it is, and the key after it is sent
gui_wait_until "the x is in the field, at its end" bash -c 'source scripts/gui/lib.sh; [[ "$(gui_text entry "Edit section text")" == *x ]]'
gui_key BackSpace; sleep 0.3
gui_key_retry 3 ctrl+Home

echo "== 2. each check can fail on the real tree (no key is sent; the state is the last chord's)"
gui_key ctrl+Home;  it_fails ctrl+End "not at the end";  it_fails ctrl+a "nothing is selected";  it_passes ctrl+Home
gui_key ctrl+End;   it_fails ctrl+Home "not at the start"; it_fails ctrl+a "nothing is selected"; it_passes ctrl+End
gui_key ctrl+a;     it_passes ctrl+a; it_fails ctrl+Home "not at the start"
gui__chord_check ctrl+b 1 && says "not one of the chords" && gui_log "ok: Ctrl+B is no chord this checks" \
  || gui_abort "a key that is no engine chord was checked: $GUI_CHORD_SAYS"
for k in a End Home; do
  gui__is_chord "$k" && gui_abort "$k alone was taken for an engine chord"
done
for k in ctrl+shift+a ctrl+shift+End shift+Home ctrl+alt+Home ctrl+A; do
  gui__is_chord "$k" && gui_abort "$k was taken for an engine chord"
done
gui_log "ok: a key that is not exactly Control and Ctrl+A, End or Home is not checked"

echo "== 3. the overview has the keyboard, not a field: the chord has nowhere to act, and the check says so"
gui_key Escape; sleep 1.5
gui_wait_until "no field has the keyboard (the overview does)" bash -c 'source scripts/gui/lib.sh; ! gui_focused | grep -q "\[entry\]"'
it_fails ctrl+End "it is not a field"
it_fails ctrl+a "it is not a field"

echo "== 4. a JSON number field, and gui_type_into (which sends Ctrl+A)"
gui_quit
gui_launch "$json" >/dev/null; sleep 1
gui_key Escape; sleep 1
gui_press button 'Number version'
gui_wait_until "version is open" gui_text_contains entry 'Number' 1.50
gui_type_into entry 'Number' '25'
gui_key ctrl+Home; gui_key ctrl+End; gui_key ctrl+a
gui_quit
echo "chords: done"
