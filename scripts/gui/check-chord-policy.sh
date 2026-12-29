#!/usr/bin/env bash
# RFC-090 §24: where a chord is sent. A script whose subject is something else than a chord sends Ctrl+A, Ctrl+End and
# Ctrl+Home with `gui_key_retry` (at most three presses, every miss logged and counted); `gui_key` never retries and is
# for `regress-chords.sh`, whose subject the chord is. A static check, no application and no display:
#
#     bash scripts/gui/check-chord-policy.sh              the scripts as they are
#     bash scripts/gui/check-chord-policy.sh --self-test  the check on a script that breaks the rule (it must fail)
#
# Fails, naming file and line, for a `gui_key` call that names one of the three chords, in any script but lib.sh and
# regress-chords.sh. (`gui_type_into` sends Ctrl+A with `gui_key_retry` itself, unless GUI_STRICT_CHORDS=1.)
set -uo pipefail
dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

scan() { # DIR — prints "file:line: text" for each offending line
  local f
  for f in "$1"/*.sh; do
    case "$(basename "$f")" in lib.sh | regress-chords.sh | check-chord-policy.sh) continue ;; esac
    # A gui_key call (not gui_key_retry) that has one of the chords among its arguments, comments ignored.
    awk -v f="$(basename "$f")" '
      /^[[:space:]]*#/ { next }
      { line = $0; sub(/#.*/, "", line) }
      line ~ /(^|[^_[:alnum:]])gui_key[[:space:]]+[^;|&]*[Cc][Tt][Rr][Ll]\+([aA]|[Ee][Nn][Dd]|[Hh][Oo][Mm][Ee])([[:space:];|&]|$)/ { print f ":" NR ": " $0 }
    ' "$f"
  done
}

# RFC-090 §24.2: both ways a chord's miss ends a run (gui_key at once, gui_key_retry after its presses) put the evidence in the
# failure message: the call `$(gui__chord_evidence)` inside a gui_abort, twice in lib.sh.
evidence_wired() { # FILE
  [ "$(awk '/^\$\(gui__chord_evidence\)"$/ { n++ } END { print n + 0 }' "$1")" -ge 2 ]
}

if [ "${1:-}" = --self-test ]; then
  t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
  printf '%s\n' 'gui_key ctrl+s' 'gui_key_retry 3 ctrl+End' 'gui_key Escape # ctrl+End in a comment' > "$t/good.sh"
  [ -z "$(scan "$t")" ] || { echo "self-test: a script that follows the rule was refused"; exit 1; }
  for bad in 'gui_key ctrl+End' 'gui_key --delay 40 ctrl+a 2 5' 'x; gui_key ctrl+Home; y' 'gui_key ctrl+A'; do
    printf '%s\n' "$bad" > "$t/bad.sh"
    [ -n "$(scan "$t")" ] || { echo "self-test: not refused: $bad"; exit 1; }
  done
  evidence_wired "$dir/lib.sh" || { echo "self-test: lib.sh itself is refused"; exit 1; }
  grep -v '^\$(gui__chord_evidence)"$' "$dir/lib.sh" > "$t/lib.sh"
  ! evidence_wired "$t/lib.sh" || { echo "self-test: a lib.sh without the evidence was not refused"; exit 1; }
  echo "check-chord-policy: self-test passed (the rule is held, and 4 forms of breaking it are each refused; a lib.sh without the chord's evidence is too)"
  exit 0
fi

evidence_wired "$dir/lib.sh" || { echo "check-chord-policy: lib.sh does not put gui__chord_evidence in both chord failures (RFC-090 §24.2)" >&2; exit 1; }
found=$(scan "$dir")
if [ -n "$found" ]; then
  echo "check-chord-policy: a chord is sent with gui_key in a script whose subject is not the chord (RFC-090 §24); use gui_key_retry 3:" >&2
  echo "$found" >&2
  exit 1
fi
echo "check-chord-policy: no script but regress-chords.sh sends an engine chord with gui_key"
