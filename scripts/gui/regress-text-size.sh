#!/usr/bin/env bash
# RFC-080 section 11.1.2 and 11.2 (0.19.0 item 10, PR 2): the text size, in the real application.
#
#     bash scripts/gui/regress-text-size.sh [choose|reset|wrong]...        (all three by default)
#
#   choose  the Settings dialog offers five sizes (100 to 200 %). Choosing "Extra large (150%)" makes the page larger at
#           once (a button is 1.5 times as wide and as high, read through AT-SPI), the file says
#           `text_size = 150`, and the next start opens at that size. Choosing "Normal" puts it back.
#   reset   "Reset to defaults" names the text size, puts it back to normal and Undo puts the large one back.
#   wrong   a settings file with a size that is not offered (180, between two sizes that are; a word, and a huge number):
#           omriss starts at the normal size, the notice names the text size, and the file keeps what it said.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(choose reset wrong)
gui_init
W="$OMRISS_GUI_WORK/text-size"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
printf '# Notes\n\nSome words.\n' > "$W/doc.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "text-size-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; }
toml_get() { python3 -I -c 'import sys,tomllib; d=tomllib.load(open(sys.argv[1],"rb")); v=d.get(sys.argv[2]); print("<absent>" if v is None else str(v).lower())' "$1" "$2"; }
settings_open() { gui_tree_has "[dialog] 'Settings"; }
settings_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[dialog] 'Settings" <<<"$t"; }
open_settings() { gui_press button 'Settings'; gui_wait_until "the Settings dialog is open" settings_open; sleep 0.4; }
close_settings() { gui_key Escape; gui_wait_until "the dialog is closed" settings_closed; }
# The Save button's width and height, in pixels: what a text size changes.
save_size() { python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss button 'Save'; }
width() { save_size | cut -d' ' -f1; }
# The page behind the dialog is hidden from assistive technology while the dialog is open: the dialog is closed,
# the button measured, and the dialog opened again.
width_behind() { close_settings; width; }
# ratio A B — A / B to two decimals.
ratio() { python3 -I -c 'import sys; print("%.2f" % (float(sys.argv[1]) / float(sys.argv[2])))' "$1" "$2"; }
# near RATIO WANT — within 5 %.
near() { python3 -I -c 'import sys; sys.exit(0 if abs(float(sys.argv[1]) / float(sys.argv[2]) - 1) < 0.05 else 1)' "$1" "$2"; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    choose)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      base=$(width)
      [ -n "$base" ] || fail "$c" "the Save button has a size" "none"
      open_settings
      [ "$(gui_tree | grep -c "\[radio button\] '\(Normal\|Large\|Extra large\|Very large\|Largest\)")" = 5 ] || fail "$c" "five sizes are offered" "$(gui_tree | grep 'radio button')"
      gui_tree_has "Normal (100%)" && gui_tree_has "Large (125%)" && gui_tree_has "Extra large (150%)" && gui_tree_has "Very large (175%)" && gui_tree_has "Largest (200%)" || fail "$c" "each size says its percent" "$(gui_tree | grep 'radio button')"
      gui_press 'radio button' 'Extra large'
      gui_wait_until "the file says 150" grep -q '^text_size = 150' "$SETTINGS"
      sleep 0.8
      big=$(width_behind)
      near "$(ratio "$big" "$base")" 1.5 || fail "$c" "the page is 1.5 times as large at once" "Save was $base px wide, is $big ($(ratio "$big" "$base"))"
      result "$c" "choosing Extra large: the page is $(ratio "$big" "$base") times as wide, the file says 150" "pass"
      gui_shot "text-size-150"
      gui_quit
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      again=$(width)
      near "$(ratio "$again" "$base")" 1.5 || fail "$c" "the next start opens at the size kept" "Save is $again px wide, it was $base at the start"
      result "$c" "the next start opens at that size, from the first frame" "pass"
      open_settings
      gui_press 'radio button' 'Normal'
      gui_wait_until "the file says 100" grep -q '^text_size = 100' "$SETTINGS"
      sleep 0.8
      back=$(width_behind)
      near "$(ratio "$back" "$base")" 1.0 || fail "$c" "Normal puts it back" "Save is $back px wide, it was $base"
      result "$c" "Normal puts it back: $back px, as at the start ($base)" "pass"
      gui_quit
      ;;
    reset)
      printf 'text_size = 125\n' > "$SETTINGS"
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      large=$(width)
      open_settings
      gui_press button 'Reset to defaults'
      gui_wait_until "the question names the text size" gui_tree_has "Text size: normal"
      gui_press button 'Reset these settings'
      gui_wait_until "the file says 100" grep -q '^text_size = 100' "$SETTINGS"
      sleep 0.8
      normal=$(width_behind)
      near "$(ratio "$large" "$normal")" 1.25 || fail "$c" "reset makes the page smaller by 1.25" "Save was $large, is $normal"
      # Undo is offered only in the dialog the reset was made in, so: choose Large again, reset, and undo at once.
      open_settings
      gui_press 'radio button' 'Large'
      gui_wait_until "the file says 125" grep -q '^text_size = 125' "$SETTINGS"
      gui_press button 'Reset to defaults'
      gui_press button 'Reset these settings'
      gui_wait_until "the file says 100" grep -q '^text_size = 100' "$SETTINGS"
      gui_press button 'Undo'
      gui_wait_until "the file says 125 again" grep -q '^text_size = 125' "$SETTINGS"
      sleep 0.8
      undone=$(width_behind)
      near "$(ratio "$undone" "$large")" 1.0 || fail "$c" "Undo puts the large size back" "Save was $large, is $undone"
      result "$c" "Reset names the size and puts it back; Undo puts it back again" "pass"
      gui_quit
      ;;
    wrong)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      base=$(width)
      gui_quit
      for wrong in '180' '"big"' '99999'; do
        printf 'text_size = %s\nline_wrap = false\n' "$wrong" > "$SETTINGS"
        gui_launch "$W/doc.md"
        gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
        gui_wait_until "the notice names the text size" gui_tree_has "text size"
        now=$(width)
        near "$(ratio "$now" "$base")" 1.0 || fail "$c" "$wrong: the page is at the normal size" "Save is $now px wide, normal is $base"
        gui_quit
        [ "$(toml_get "$SETTINGS" text_size)" = "$(printf '%s' "$wrong" | tr -d '"')" ] || fail "$c" "$wrong: the file keeps what it said" "$(cat "$SETTINGS")"
      done
      result "$c" "180, a word and a huge number: normal size, named, kept as written" "pass"
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
result "all" "${cases[*]}" "ok"
