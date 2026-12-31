#!/usr/bin/env bash
# RFC-080 section 5.1, 5.5 (0.19.0 item 10, PR 4): the font for writing and the line spacing, in the real application.
#
#     bash scripts/gui/regress-writing.sh [choose|restart|wrong]...        (all three by default)
#
#   choose   the Display disclosure of Settings (closed until opened) offers three fonts and three spacings.
#            Choosing Loose draws the lines of the Writing Area 1.5 times as far apart, and Serif draws the same
#            words in another width, both read from a screenshot of the editor; the file says
#            `line_spacing = "loose"` and `writing_font = "serif"`. Choosing Normal and Monospace puts them back.
#   restart  what is kept in the file is what the next start opens in, from the first frame.
#   wrong    a name this build does not have: the writing is as it always was, the notice names the font for
#            writing and the line spacing, and the file keeps what it said.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(choose restart wrong)
gui_init
W="$OMRISS_GUI_WORK/writing"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
for i in $(seq 1 14); do echo "Line $i of the writing."; done > "$W/doc.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "writing-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; }
toml_get() { python3 -I -c 'import sys,tomllib; d=tomllib.load(open(sys.argv[1],"rb")); v=d.get(sys.argv[2]); print("<absent>" if v is None else str(v).lower())' "$1" "$2"; }
settings_open() { gui_tree_has "[dialog] 'Settings"; }
settings_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[dialog] 'Settings" <<<"$t"; }
open_settings() { gui_press button 'Settings'; gui_wait_until "the Settings dialog is open" settings_open; sleep 0.4; }
close_settings() { gui_key Escape; gui_wait_until "the dialog is closed" settings_closed; }
# set_up: how the writing is drawn now, `PITCH WIDTH`, from a screenshot of the editor (the dialog is closed: the
# page behind it is hidden from assistive technology while it is open).
set_up() {
  local box
  box=$(python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss entry 'Edit section text' box) || { echo ""; return 1; }
  gui_shot "writing-now" >/dev/null
  python3 -I "$GUI_DIR/png_text_rows.py" "$OMRISS_GUI_EVIDENCE/writing-now.png" $box
}
pitch() { cut -d' ' -f1 <<<"$1"; }
width() { cut -d' ' -f2 <<<"$1"; }
near() { python3 -I -c 'import sys; sys.exit(0 if abs(float(sys.argv[1]) / float(sys.argv[2]) - float(sys.argv[3])) < 0.07 else 1)' "$1" "$2" "$3"; }
differs() { python3 -I -c 'import sys; a, b = float(sys.argv[1]), float(sys.argv[2]); sys.exit(0 if abs(a / b - 1) > 0.08 else 1)' "$1" "$2"; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    choose)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      base=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      open_settings
      gui_tree_has "[radio button] 'Sans-serif" && fail "$c" "the font is not shown before Display is opened" "it is"
      gui_press button 'Display'
      gui_wait_until "the fonts are offered" gui_tree_has "[radio button] 'Sans-serif"
      for want in 'Sans-serif' 'Serif' 'Monospace' 'Normal' 'Relaxed' 'Loose'; do
        gui_tree_has "[radio button] '$want" || fail "$c" "'$want' is offered" "$(gui_tree | grep 'radio button')"
      done
      gui_press 'radio button' 'Loose'
      gui_wait_until "the file says loose" grep -q '^line_spacing = "loose"' "$SETTINGS"
      close_settings; sleep 0.8
      loose=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      near "$(pitch "$loose")" "$(pitch "$base")" 1.5 || fail "$c" "Loose: the lines are 1.5 times as far apart" "pitch was $(pitch "$base"), is $(pitch "$loose")"
      result "$c" "Loose: the lines went from $(pitch "$base") to $(pitch "$loose") px apart (1.5 times), the file says loose" "pass"
      open_settings
      gui_press 'radio button' 'Serif'
      gui_wait_until "the file says serif" grep -q '^writing_font = "serif"' "$SETTINGS"
      close_settings; sleep 0.8
      serif=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      differs "$(width "$serif")" "$(width "$base")" || fail "$c" "Serif: the same words are set in another width" "width was $(width "$base"), is $(width "$serif")"
      result "$c" "Serif: the same words are $(width "$base") px wide, now $(width "$serif"); the file says serif" "pass"
      gui_shot "writing-serif-loose"
      open_settings
      gui_press 'radio button' 'Normal Lines'
      gui_press 'radio button' 'Monospace'
      gui_wait_until "the file says mono and normal" bash -c "grep -q '^writing_font = \"mono\"' '$SETTINGS' && grep -q '^line_spacing = \"normal\"' '$SETTINGS'"
      close_settings; sleep 0.8
      back=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      near "$(pitch "$back")" "$(pitch "$base")" 1.0 || fail "$c" "Normal puts the spacing back" "pitch was $(pitch "$base"), is $(pitch "$back")"
      [ "$(width "$back")" = "$(width "$base")" ] || fail "$c" "Monospace puts the font back" "width was $(width "$base"), is $(width "$back")"
      result "$c" "Normal and Monospace put it back: $back, as at the start ($base)" "pass"
      gui_quit
      ;;
    restart)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      base=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      gui_quit
      printf 'writing_font = "serif"\nline_spacing = "relaxed"\n' > "$SETTINGS"
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      sleep 0.8
      now=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      near "$(pitch "$now")" "$(pitch "$base")" 1.25 || fail "$c" "the next start has the spacing kept" "pitch was $(pitch "$base"), is $(pitch "$now")"
      differs "$(width "$now")" "$(width "$base")" || fail "$c" "the next start has the font kept" "width was $(width "$base"), is $(width "$now")"
      result "$c" "the next start opens in serif, relaxed: $now (it was $base)" "pass"
      gui_quit
      ;;
    wrong)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      base=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      gui_quit
      printf 'writing_font = "comic"\nline_spacing = 2\n' > "$SETTINGS"
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      # The notice stands in the Writing Area's column now (RFC-080 section 15.1 item 4), past the first 160 characters of the page's text that the
      # tree's dump prints: its words are read from the whole text of the page.
      gui_wait_until "the notice names the font and the spacing" gui_page_says "could not be read: font for writing, line spacing"
      sleep 0.5
      now=$(set_up) || fail "$c" "the writing can be read" "no rows of text found"
      [ "$now" = "$base" ] || fail "$c" "the writing is as it always was" "was $base, is $now"
      gui_quit
      grep -q 'writing_font = "comic"' "$SETTINGS" && grep -q '^line_spacing = 2' "$SETTINGS" || fail "$c" "the file keeps what it said" "$(cat "$SETTINGS")"
      result "$c" "a wrong font and a wrong spacing are named, the writing is unchanged, the file keeps them" "pass"
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
result "all" "${cases[*]}" "ok"
