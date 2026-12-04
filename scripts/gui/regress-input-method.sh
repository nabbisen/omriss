#!/usr/bin/env bash
# RFC-090 §8.2.5: Japanese typed through a real input method (fcitx5 with Mozc, a private one)
# arrives whole, where it was typed, and is saved: in a section's text at its start, with Ctrl+S
# while a word is still being composed, in a JSON text value, and in Search.
#
#     bash scripts/gui/regress-input-method.sh [CASE…]       (OMRISS_BIN names the build)
#
# Keys are sent as the keyboard would send them (XTEST, to the focused window), one at a time.
# The words expected are what Mozc's first candidate is with no history, in a fresh profile.
set -uo pipefail
export OMRISS_GUI_IM=mozc
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
[ "$OMRISS_GUI_MODE" = private ] || gui_abort "this scenario needs the private session's input method"
gui_init

keys() { # KEY… — one at a time, to the window under test
  gui_focus_window
  local k; for k in "$@"; do DISPLAY=$OMRISS_GUI_DISPLAY xdotool key "$k"; sleep 0.06; done
}
word() { keys $(printf '%s' "$1" | fold -w1 | tr '\n' ' '); }      # romaji, composing
convert() { sleep 0.3; keys space; sleep 0.6; keys Return; sleep 0.6; }  # first candidate

holds() { # EXPECTED
  if python3 -I -c 'import sys; sys.exit(0 if open(sys.argv[1], "rb").read() == sys.argv[2].encode() else 1)' "$file" "$1"; then
    gui_log "ok: the file is as expected"
  else
    gui_abort "the file is $(gui_bytes "$file"), expected $(python3 -I -c 'import sys; print(repr(sys.argv[1]))' "$1")"
  fi
}
start() { # NAME CONTENT
  file="$OMRISS_GUI_WORK/$1"; printf '%s' "$2" > "$file"
  gui_launch "$file" >/dev/null; sleep 1.5
}
save() { gui_key ctrl+s; sleep 1.5; }

BODY=$'# One\n\nalpha\n\n# Two\n\nbeta\n'

section() { # a sentence at the start of a section: caret before the text already there
  start s.md "$BODY"; gui_focus_node entry 'Edit section text'; gui_key ctrl+Home; sleep 0.5
  local i
  for i in 1 2 3; do word nihongo; convert; word desu; keys Return; sleep 0.4; done
  save
  holds "${BODY/$'# One\n\n'/$'# One\n日本語です日本語です日本語です\n'}"
}

save-composing() { # Ctrl+S while a word is composed, then the word is finished
  start c.md "$BODY"; gui_focus_node entry 'Edit section text'; gui_key ctrl+End; sleep 0.5
  word nihonn; sleep 0.5; gui_focus_window; DISPLAY=$OMRISS_GUI_DISPLAY xdotool key ctrl+s; sleep 1.5
  # What Ctrl+S does here is the input method's to decide (Mozc may keep it); either way
  # nothing may be lost or doubled by it. Reported, not asserted.
  gui_log "the file after Ctrl+S, still composing: $(gui_bytes "$file")"
  keys Return; sleep 1; word go; keys Return; sleep 1
  save
  gui_log "the file: $(gui_bytes "$file")"
  gui_check "にほん and ご are there once each, in order" \
    python3 -I -c 'import sys; t=open(sys.argv[1], encoding="utf-8").read(); sys.exit(0 if t.count("にほん")==1 and t.count("ご")==1 and t.index("にほん")<t.index("ご") and "# Two\n\nbeta\n" in t else 1)' "$file"
}

json() {
  local doc=$'{\n  "name": "",\n  "n": 1\n}\n'
  start j.json "$doc"; gui_focus_node entry 'Text'; sleep 0.5
  word nihongo; convert; save
  holds "${doc/\"\"/\"日本語\"}"
}

search() {
  start q.md $'# One\n\nalpha\n\n# Two\n\n日本語\n'
  gui_key ctrl+f; sleep 1
  word nihongo; convert; sleep 1.5
  gui_check "Search found the word" gui_tree_has "[button] 'Document › Two"
}

cases=(section save-composing json search)
[ "$#" -eq 0 ] || cases=("$@")
for c in "${cases[@]}"; do
  echo "== $c"
  "$c"
  gui_quit >/dev/null
  echo "PASS $c"
done
echo "regress-input-method: done"
