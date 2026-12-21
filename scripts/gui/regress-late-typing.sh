#!/usr/bin/env bash
# RFC-090 §8.1: typing that arrives between omriss deciding to write a field and the page
# writing it is never lost, and the action that crossed it does what §8.1.2 says: a commit's
# own write is skipped, a move stands, an action on the history or structure is taken back.
#
#     bash scripts/gui/build-late-typing.sh /tmp/omriss-late
#     OMRISS_BIN=/tmp/omriss-late/omriss bash scripts/gui/regress-late-typing.sh [CASE…]
#
#     bash scripts/gui/build-late-typing.sh --delay 2500 /tmp/omriss-slow
#     OMRISS_LATE=delay OMRISS_BIN=/tmp/omriss-slow/omriss bash scripts/gui/regress-late-typing.sh
#
# The late key is injected by the first build (F13 a "Q", F14 a "7"); with the second it is a
# real keystroke, and only the cases whose field stays on screen run. Every case checks the
# saved file byte for byte. `crlf`, `cr` and `stress` use no late key and run on any build.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

mode=${OMRISS_LATE:-inject}
gui_init

MD=$'# One\n\nalpha\n\n# Two\n\nbeta\n\n# Three\n\ngamma\n'
JSON=$'{\n  "name": "n",\n  "other": "o",\n  "count": 12,\n  "limit": 34,\n  "box": { "a": 1 },\n  "crate": { "b": 2 }\n}\n'
NOT_RUN='Not done: typing arrived'
file=""

# ── the application ──────────────────────────────────────────────────────────

start() { # NAME CONTENT
  file="$OMRISS_GUI_WORK/$1"
  printf '%s' "$2" > "$file"
  gui_launch "$file" >/dev/null
  gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
  sleep 1
}
type_() { gui_key --delay 40 "$@"; sleep 0.8; }
# A save is over when the application answers again: it holds the window while it writes (RFC-090 §22; an fsync took up to
# 2 s), and an accessibility query is answered only then. What comes next (a key to arm, a file to change) is not sent
# before that. (A commit writes too.)
save() { gui_key ctrl+s; sleep 0.3; gui_tree > /dev/null; sleep 1.5; settle; }
field() { gui_focus_node entry "$1"; sleep 0.3; }
body() { field 'Edit section text'; }
# The heading, with or without the unsaved dot.
shows() { gui_wait_until "the view shows $1" gui_tree_has "[heading] '$1"; }

# search WORD RESULT — open Search, look for WORD, wait for the result button RESULT.
search() {
  gui_key ctrl+f; sleep 0.8
  # The box keeps the last query: it is emptied with plain keys. Ctrl+A is not used: now and then the engine does not act
  # on a chord with Control that it takes for its own (the page's log: `keydown a ctrl=true` and no selection; RFC-090
  # §22), and the new word was then added to the old one.
  gui_key End; gui_key --repeat 40 --delay 15 BackSpace
  gui_key --delay 40 $(printf '%s' "$1" | fold -w1 | tr '\n' ' ')
  gui_wait_until "a result for $1" gui_tree_has "[button] '$2"
}
# Pressing a result closes Search; a panel still open is closed here.
close_search() { sleep 0.5; ! gui_tree_has "[landmark] 'Search'" || { gui_press button 'Close'; sleep 0.8; }; }

# ── the late key ─────────────────────────────────────────────────────────────

# Ctrl+End in the field that has the keyboard, and **until its caret is at the end of its text** (RFC-090 §22). The key
# reaches the page with Control held and nothing takes it, and now and then the engine still does not move the caret
# (the page's log: `keydown End ctrl=true`, no `selectionchange`; in the other runs it follows within 2 ms). A key that
# did not do its work is pressed again: Ctrl+End is the same pressed twice.
to_end() { # [NAME of the field, default the section's]
  local name=${1:-Edit section text} i at
  for i in 1 2 3 4 5 6; do
    gui_key ctrl+End; sleep 0.3
    at=$(gui_caret entry "$name" 2>/dev/null) || at=""
    if [ -n "$at" ] && [ "${at% *}" = "${at#* }" ]; then
      [ "$i" = 1 ] || gui_log "ok: the caret is at the end ($at), after $i presses of Ctrl+End"
      return 0
    fi
  done
  gui_abort "Ctrl+End did not move the caret to the end after 6 presses: caret and length '$at'"
}

# Before the action: arm the injected key (KEY: q or 7).
arm() { [ "$mode" != inject ] || { if [ "$1" = q ]; then gui_key F13; else gui_key F14; fi; sleep 0.2; }; }
# After the action: type the real one, while the write waits.
late() { # KEY [FIELD-TO-FOCUS-FIRST]
  if [ "$mode" = delay ]; then
    # A field focused again by the harness: say where its caret is.
    [ -z "${2:-}" ] || { gui_focus_node entry "$2"; to_end "$2"; }
    if [ "$1" = q ]; then gui_key shift+q; else gui_key 7; fi
    sleep 7                 # two delayed writes: the refused one, and what follows it
  else
    sleep 2
  fi
}

# Before an action: the writes of the setup have been made (they are delayed too).
settle() { [ "$mode" != delay ] || sleep 7; }

# ── what is checked ──────────────────────────────────────────────────────────

# The file's bytes, as expected. **A save takes as long as the disk takes** (RFC-090 §22: an fsync on btrfs took 1.1 to
# 2 s now and then, and the window is held meanwhile), so a file that is not yet what it should be is waited for, up to
# 15 s, and only then is it a failure. No scenario may assume that a save is over after a fixed time.
holds() { # EXPECTED
  local i
  for i in $(seq 60); do
    if python3 -I -c 'import sys; sys.exit(0 if open(sys.argv[1], "rb").read() == sys.argv[2].encode() else 1)' "$file" "$1"; then
      gui_log "ok: the file is as expected"
      return 0
    fi
    sleep 0.25
  done
  gui_abort "the file is $(gui_bytes "$file"), expected $(python3 -I -c 'import sys; print(repr(sys.argv[1]))' "$1")"
}
# The text of the field ends with TEXT (atspi_text.py writes the text as it is).
field_ends_with() { gui_text entry 'Edit section text' 2>/dev/null | python3 -I -c 'import sys; sys.exit(0 if sys.stdin.read().endswith(sys.argv[1]) else 1)' "$1"; }
refused() { gui_wait_until "the status says the action did not run" gui_tree_has "$NOT_RUN"; gui_log "ok: status: not done"; }
not_refused() { ! gui_tree_has "$NOT_RUN" || gui_abort "the status says an action did not run"; }

# ── Markdown: the commit's own write ─────────────────────────────────────────

commit() {
  start m.md "$MD"; body; type_ z
  arm q; gui_key ctrl+s; late q
  not_refused
  holds "${MD/alpha$'\n\n'/alpha$'\n\nz\n'}"
  save
  holds "${MD/alpha$'\n\n'/alpha$'\n\nzQ\n'}"
}

# RFC-090 §15: the commit split the section (a heading was typed), and a key crossed its write.
# Only that key is written, where it was typed; the second save finds nothing written twice.
SPLIT=${MD/alpha$'\n\n'/alpha$'\n\n# Split\ntail\n'}
SPLIT_Q=${MD/alpha$'\n\n'/alpha$'\n\n# Split\ntailQ\n'}
type_split() { type_ numbersign space shift+s p l i t Return t a i l; }

split-commit() {
  start m.md "$MD"; body; type_split
  arm q; gui_key ctrl+s; late q
  not_refused
  holds "$SPLIT"
  save
  holds "$SPLIT_Q"
}

# One key press saves the split and moves: Forward, while the field still has the keyboard.
# (Search would not do: opening it takes the focus, which saves the split first.)
split-move() {
  start m.md "$MD"; body
  search beta 'Document › Two'; gui_press button 'Document › Two'; shows Two; close_search
  body; gui_key alt+Left; sleep 1.5; shows One
  body; to_end; type_split
  arm q; gui_key alt+Right; late q
  shows Two; not_refused
  save; holds "$SPLIT_Q"
}

# ── Markdown: moves ──────────────────────────────────────────────────────────

# ONE_Q: the first section holds the saved "z" and the late "Q".
ONE_Z=${MD/alpha$'\n\n'/alpha$'\n\nz\n'}
ONE_ZQ=${MD/alpha$'\n\n'/alpha$'\n\nzQ\n'}

# The accessible text of a text area leaves out one newline at its end.
two_is_shown() { [ "$(gui_text entry 'Edit section text')" = $'\nbeta' ]; }

move-section() {
  start m.md "$MD"; body; type_ z; save; holds "$ONE_Z"
  to_end          # a field focused again by the harness has its caret at the end
  search beta 'Document › Two'
  arm q; gui_press button 'Document › Two'; late q 'Edit section text'
  shows Two; not_refused
  gui_wait_until "Two shows its own text" two_is_shown
  save; holds "${MD/alpha$'\n\n'/alpha$'\n\nz\nQ\n'}"
}

# Delay mode only: Ctrl+S while the move's write is still waiting. The late typing is for
# the section before; it must not be in the draft that this save commits to the new one.
save-while-waiting() {
  [ "$mode" = delay ] || gui_abort "save-while-waiting needs OMRISS_LATE=delay"
  start m.md "$MD"; body; type_ z; save; holds "$ONE_Z"
  search beta 'Document › Two'
  gui_press button 'Document › Two'
  gui_focus_node entry 'Edit section text'; to_end; gui_key shift+q; sleep 0.3
  gui_key ctrl+s
  sleep 8; save; holds "${MD/alpha$'\n\n'/alpha$'\n\nz\nQ\n'}"
}

move-pending() { # typing not yet saved: the commit's write and the move's are both refused
  start m.md "$MD"; body; type_ z
  search beta 'Document › Two'
  arm q; gui_press button 'Document › Two'; late q 'Edit section text'
  shows Two; not_refused
  save; holds "$ONE_ZQ"
}

move-back() {
  start m.md "$MD"; body
  search beta 'Document › Two'; gui_press button 'Document › Two'; shows Two; close_search
  body; settle; to_end
  arm q; gui_key alt+Left; late q
  shows One; not_refused
  save; holds "${MD/beta$'\n\n'/beta$'\n\nQ\n'}"
}

leave() { # KEYS NAME — the field leaves the page
  start m.md "$MD"; body; type_ z; save; holds "$ONE_Z"
  arm q; gui_key "$1"; late q
  not_refused
  save; holds "$ONE_ZQ"
}
leave-overview() { leave Escape; gui_wait_until "the overview" gui_tree_has "[button] 'H1 Two'"; }
leave-preview() { leave ctrl+shift+p; ! gui_tree_has "Edit section text" || gui_abort "the preview did not open"; }
leave-raw() { leave ctrl+grave; gui_wait_until "the plain file text" gui_tree_has "[button] 'Edit'"; }

leave-raw-editor() { # the plain file text's own field
  start m.md "$MD"
  gui_key ctrl+grave; gui_wait_until "Edit" gui_text button 'Edit'; gui_press button 'Edit'
  gui_wait_until "the editor" gui_tree_has "Edit the file text"; field 'Edit the file text'; to_end 'Edit the file text'
  type_ y; save; holds "${MD}y"
  arm q; gui_key ctrl+grave; late q
  not_refused
  save; holds "${MD}yQ"
}

# ── Markdown: the history and the structure ──────────────────────────────────

undo() {
  start m.md "$MD"; body; type_ z; save
  arm q; gui_key ctrl+z; late q
  refused
  holds "$ONE_Z"          # nothing was saved by this
  save; holds "$ONE_ZQ"
  gui_key ctrl+z; sleep 1.5; not_refused; save; holds "$ONE_Z"   # and it runs when pressed again
}

redo() {
  start m.md "$MD"; body; type_ z; save
  gui_key ctrl+z; sleep 1.5; settle; save; holds "$MD"
  arm q; gui_key ctrl+y; late q
  refused
  save; holds "${MD/alpha$'\n\n'/alpha$'\n\nQ\n'}"
}

raw-undo() {
  start m.md "$MD"
  gui_key ctrl+grave; gui_wait_until "Edit" gui_text button 'Edit'; gui_press button 'Edit'
  gui_wait_until "the editor" gui_tree_has "Edit the file text"; field 'Edit the file text'; to_end 'Edit the file text'
  type_ y; save
  arm q; gui_key ctrl+z; late q
  refused
  save; holds "${MD}yQ"
}

structure() { # the row menu: the first section moves down
  start m.md "$MD"; body; to_end
  gui_press 'combo box' 'Section actions'; gui_wait_until "the menu" gui_tree_has "[menu item] 'Move down'"
  arm q; gui_press 'menu item' 'Move down'; late q 'Edit section text'
  refused; shows One
  save; holds "${MD/alpha$'\n\n'/alpha$'\n\nQ\n'}"
}

add-section() { # the title dialog's confirmation
  start m.md "$MD"; body; to_end
  gui_press button 'Add section after'; gui_wait_until "the dialog" gui_tree_has "[dialog] 'Add Section After'"
  gui_key --delay 40 N e w; sleep 0.5
  arm q; gui_press button 'Add'; late q 'Edit section text'
  refused; shows One
  save; holds "${MD/alpha$'\n\n'/alpha$'\n\nQ\n'}"
}

reload() {
  start m.md "$MD"; body; type_ z; save
  # The save is over when the file holds it **and** the text it wrote back, with its last newline, is in the field
  # (RFC-090 §22). The case changes the file under the application, and types, only after that: a key typed before the
  # write-back lands before the newline, and a file changed before the save's rename is overwritten by it.
  holds "${MD/alpha$'\n\n'/alpha$'\n\nz\n'}"
  gui_wait_until "the saved text is back in the field" field_ends_with $'z\n'
  printf '# Other\n' > "$file"
  type_ w; to_end; gui_key ctrl+s
  gui_wait_until "the conflict dialog" gui_tree_has "[button] 'Reload"
  arm q; gui_press button 'Reload'; late q 'Edit section text'
  refused
  holds $'# Other\n'
  gui_key ctrl+s
  gui_wait_until "saving asks again" gui_tree_has "[button] 'Reload"
  gui_press button 'Overwrite'; sleep 1.5
  holds "${MD/alpha$'\n\n'/alpha$'\n\nzw\nQ\n'}"
}

# ── JSON ─────────────────────────────────────────────────────────────────────

json_is() { holds "$1"; }

json-text-move() {
  start j.json "$JSON"; shows name
  field Text; gui_key End
  search other 'Key Document › other'
  arm q; gui_press button 'Key Document › other'; late q Text
  shows other; not_refused
  save; json_is "${JSON/\"n\"/\"nQ\"}"
}

json-text-leave() {
  start j.json "$JSON"; shows name; field Text; gui_key End
  arm q; gui_key Escape; late q
  not_refused
  save; json_is "${JSON/\"n\"/\"nQ\"}"
}

json-number-move() {
  start j.json "$JSON"; shows name
  search count 'Key Document › count'; gui_press button 'Key Document › count'; shows count; close_search
  settle; field Number; gui_key End
  search limit 'Key Document › limit'
  arm 7; gui_press button 'Key Document › limit'; late 7 Number
  shows limit; not_refused
  save; json_is "${JSON/12/127}"
}

json-number-undo() {
  start j.json "$JSON"; shows name
  search count 'Key Document › count'; gui_press button 'Key Document › count'; shows count; close_search
  settle; field Number; gui_key End; type_ 5; save; json_is "${JSON/12/125}"
  arm 7; gui_key ctrl+z; late 7
  refused
  save; json_is "${JSON/12/1257}"
  gui_key ctrl+z; sleep 1.5; save; json_is "${JSON/12/125}"
}

json-group-move() {
  start j.json "$JSON"; shows name
  search box 'Key Document › box'; gui_press button 'Key Document › box'; shows box; close_search
  gui_press button 'Show this part as text'
  gui_wait_until "the group's text" gui_tree_has "[entry]"
  local entry; entry=$(gui_tree | grep -o "\[entry\] '[^']*'" | head -1 | sed "s/\[entry\] '//; s/'$//")
  field "$entry"; gui_key ctrl+Home; gui_key --delay 40 Right Right Right Right Right Right Right
  search crate 'Key Document › crate'
  arm 7; gui_press button 'Key Document › crate'; late 7 "$entry"
  shows crate; not_refused
  save; json_is "${JSON/\"a\": 1/\"a\": 71}"
}

# ── no late key: no false refusals, and nothing rewritten ────────────────────

quiet() { # NAME NEWLINE — moves, undo and redo on a file with these line endings
  local text=${MD//$'\n'/$2}
  start "$1.md" "$text"; body
  search beta 'Document › Two'; gui_press button 'Document › Two'; shows Two; close_search
  body; gui_key alt+Left; sleep 1.5; shows One
  gui_key alt+Right; sleep 1.5; shows Two
  gui_key Escape; sleep 1.5
  gui_press button 'H1 Two'; sleep 1.5; shows Two
  gui_key ctrl+shift+p; sleep 1.5; gui_key ctrl+shift+p; sleep 1.5
  gui_key ctrl+grave; sleep 1.5; gui_key ctrl+grave; sleep 1.5
  not_refused; save; holds "$text"
  body; to_end; type_ z; save
  gui_wait_until "the typing is saved" grep -q z "$file"
  gui_key ctrl+z; sleep 1.5; not_refused; save; holds "$text"
  gui_key ctrl+y; sleep 1.5; not_refused; save
  gui_wait_until "redo brought it back" grep -q z "$file"
}
crlf() { quiet crlf $'\r\n'; }
cr() { quiet cr $'\r'; }

# The file holds N "m" (typed and kept) and no "k" (typed and undone).
stress_counts() { [ "$(python3 -I -c 'import sys; t=open(sys.argv[1]).read(); print(t.count("m"), t.count("k"))' "$file")" = "$1 0" ]; }
# Every write is answered: typing after many undos still reaches the draft. (An answer
# lost with its finished script left the field deaf; WebKit collects at its own times, so
# this repeats.)
stress() {
  start s.md $'# One\n\n'; body
  local i n=${OMRISS_STRESS:-30}
  for i in $(seq "$n"); do
    gui_key m; sleep 0.3; gui_key ctrl+s; sleep 0.4
    gui_key k; sleep 0.3; gui_key ctrl+z; sleep 0.5
  done
  save
  # The last save may still be running: the file is waited for (RFC-090 §22), as `holds` waits.
  gui_wait_until "all $n typed are in the file and no undone one" stress_counts "$n"
  gui_log "ok: $n of $n kept, every undo ran"
}

inject_only=(commit split-commit split-move move-pending leave-overview leave-preview leave-raw leave-raw-editor json-text-leave json-group-move)
both=(move-section move-back undo redo raw-undo structure add-section reload json-text-move json-number-move json-number-undo)
neutral=(crlf cr stress)
if [ "$#" -gt 0 ]; then cases=("$@")
elif [ "$mode" = delay ]; then cases=("${both[@]}" save-while-waiting)
else cases=("${inject_only[@]}" "${both[@]}" "${neutral[@]}")
fi

for c in "${cases[@]}"; do
  echo "== $c"
  "$c"
  gui_quit >/dev/null
  echo "PASS $c"
done
echo "regress-late-typing: done (${#cases[@]} cases, late key: $mode)"
