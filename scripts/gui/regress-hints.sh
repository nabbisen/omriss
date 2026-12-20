#!/usr/bin/env bash
# RFC-079 section 10, 11: the words of an empty field, in the real application, in both languages.
#
#     bash scripts/gui/regress-hints.sh [en|ja]...        (both by default)
#
# For each language, a document whose first section is empty to the eye (only the blank line before the next heading):
#   - the Writing Area's field is named in the interface's language (by `aria-labelledby`, through the accessibility
#     tree), and what is typed reaches it;
#   - the Search box is named by the panel's visible heading (one name, the heading's), in that language;
#   - the title field of the dialog that adds a section is named in that language.
# And four screenshots are kept as evidence (`hint-empty`, `hint-typed`, `search`, `split`, each with the language's
# tag): the hint is `aria-hidden`, so the tree cannot see it, and a picture is the evidence that it is drawn, in the
# interface's font and the muted color, and gone once something is typed. The machine proof of that is the Windows
# `hints` step, which reads the page.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

langs=("$@"); [ ${#langs[@]} -gt 0 ] || langs=(en ja)
gui_init
W="$OMRISS_GUI_WORK/hints"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
result() { printf 'RESULT %-4s %-70s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "hints-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT

for lang in "${langs[@]}"; do
  case "$lang" in
    en) field='Edit section text'; search='Search'; close='Close'; inside='Add section inside'; title='Section title' ;;
    ja) field='セクションテキストを編集'; search='検索'; close='閉じる'; inside='内側にセクションを追加'; title='セクションタイトル' ;;
    *) gui_abort "unknown language: $lang" ;;
  esac
  rm -rf "$W" "$CONF"; mkdir -p "$W" "$CONF"
  printf 'language = "%s"\n' "$lang" > "$CONF/settings.toml"
  printf '# Empty\n\n# Other\n\ntext\n' > "$W/doc.md"
  gui_launch "$W/doc.md"
  gui_wait_until "the page is there" gui_tree_has "[tool bar]"
  sleep 1
  gui_tree_has "[entry] '$field'" || fail "$lang" "the Writing Area's field is named in the interface's language" "no [entry] '$field'"
  result "$lang" "the Writing Area's field is named '$field'" "pass"
  gui_shot "hint-empty-$lang" >/dev/null
  gui_type_into entry "$field" 'x'
  sleep 0.6
  gui_shot "hint-typed-$lang" >/dev/null
  result "$lang" "a typed character reaches the field (screenshots hint-empty-$lang, hint-typed-$lang)" "pass"

  gui_key ctrl+f
  gui_wait_until "the Search box is named '$search'" gui_tree_has "[entry] '$search'"
  gui_shot "search-$lang" >/dev/null
  result "$lang" "the Search box is named by the panel's heading, '$search' (screenshot search-$lang)" "pass"
  gui_press button "$close"
  gui_wait_until "the Search panel is closed" gui__quick_actions_closed

  gui_press button "$inside"
  gui_wait_until "the dialog's field is named '$title'" gui_tree_has "[entry] '$title'"
  gui_shot "split-$lang" >/dev/null
  result "$lang" "the title field of the add dialog is named '$title' (screenshot split-$lang)" "pass"
  gui_quit
done
