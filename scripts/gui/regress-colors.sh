#!/usr/bin/env bash
# RFC-080 section 11.1.4 and 11.2 (0.19.0 item 10, PR 3): the colors, in the real application.
#
#     bash scripts/gui/regress-colors.sh [choose|restart|wrong]...        (all three by default)
#
#   choose   the Settings dialog offers five choices, each by its name (the first says what the computer asks
#            for now). Choosing each palette makes the page draw in it at once: the color most pixels of the
#            window have (read from a screenshot) is that palette's --bg or --panel, as style.css says them,
#            and the file says `colors = "<name>"`. "Same as my computer" takes the key away.
#   restart  a palette kept in the file is the one the next start opens in, from the first frame.
#   wrong    a name this build does not have (and a number): omriss starts in the computer's colors, the
#            notice names the colors, and the file keeps what it said.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(choose restart wrong)
gui_init
W="$OMRISS_GUI_WORK/colors"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
CSS="$(dirname "${BASH_SOURCE[0]}")/../../crates/app/assets/style.css"
rm -rf "$W"; mkdir -p "$W"
printf '# Notes\n\nSome words.\n' > "$W/doc.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "colors-FAIL-$1"; exit 1; }
trap 'gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; }
toml_get() { python3 -I -c 'import sys,tomllib; d=tomllib.load(open(sys.argv[1],"rb")); v=d.get(sys.argv[2]); print("<absent>" if v is None else str(v).lower())' "$1" "$2"; }
settings_open() { gui_tree_has "[dialog] 'Settings"; }
settings_closed() { local t; t=$(gui_tree 2>/dev/null) || return 1; grep -qF -- "[button] 'Save" <<<"$t" && ! grep -qF -- "[dialog] 'Settings" <<<"$t"; }
open_settings() { gui_press button 'Settings'; gui_wait_until "the Settings dialog is open" settings_open; sleep 0.4; }
close_settings() { gui_key Escape; gui_wait_until "the dialog is closed" settings_closed; }
# token PALETTE NAME: a palette's token, as style.css writes it.
token() { python3 -I - "$CSS" "$1" "$2" <<'PY'
import re, sys
css, palette, name = sys.argv[1:4]
text = open(css, encoding="utf-8").read()
head = ':root, [data-colors="dark"]' if palette == "dark" else '\n[data-colors="%s"]' % palette
block = text[text.index(head):]
block = block[block.index("{") + 1:block.index("}")]
print(re.search(r"%s:\s*(#[0-9a-fA-F]{6})" % re.escape(name), block).group(1).lower())
PY
}
# dominant: the color most pixels of the window have, with the dialog closed.
dominant() { gui_shot "colors-now" >/dev/null; python3 -I "$GUI_DIR/png_dominant.py" "$OMRISS_GUI_EVIDENCE/colors-now.png"; }
# is_palette PALETTE COLOR: the color is that palette's page color or panel color.
is_palette() { [ "$2" = "$(token "$1" --bg)" ] || [ "$2" = "$(token "$1" --panel)" ]; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    choose)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      open_settings
      for name in 'Same as my computer' 'Light' 'Dark' 'Light, high contrast' 'Dark, high contrast'; do
        gui_tree_has "[radio button] '$name" || fail "$c" "the choice '$name' is offered" "$(gui_tree | grep 'radio button')"
      done
      gui_tree_has "currently: Light" || gui_tree_has "currently: Dark" || fail "$c" "the computer's choice says what it is now" "$(gui_tree | grep 'radio button')"
      [ "$(gui_tree | grep -cE "\[radio button\] '((Light|Dark)[,']|Same as my computer \(currently: (Light|Dark))")" = 5 ] || fail "$c" "five choices" "$(gui_tree | grep 'radio button')"
      for pair in "Dark, high contrast:dark-high" "Light, high contrast:light-high" "Light:light" "Dark:dark"; do
        name="${pair%%:*}"; attr="${pair##*:}"
        gui_press 'radio button' "$name"
        gui_wait_until "the file says $attr" grep -q "^colors = \"$attr\"" "$SETTINGS"
        close_settings
        sleep 0.8
        got=$(dominant)
        is_palette "$attr" "$got" || fail "$c" "$attr: the window is drawn in its colors" "most pixels are $got; bg $(token "$attr" --bg), panel $(token "$attr" --panel)"
        result "$c" "$name: the window is drawn in $got, the file says $attr" "pass"
        open_settings
      done
      # The language has a choice of the same name; this one says a palette.
      gui_press 'radio button' "$(gui_tree | sed -n "s/.*\[radio button\] '\(Same as my computer (currently: \(Light\|Dark\)[^']*)\)'.*/\1/p" | head -1)"
      gui_wait_until "the key is gone" bash -c "! grep -q '^colors' '$SETTINGS'"
      result "$c" "Same as my computer takes the key away" "pass"
      gui_quit
      ;;
    restart)
      for attr in dark-high light-high light dark; do
        printf 'colors = "%s"\n' "$attr" > "$SETTINGS"
        gui_launch "$W/doc.md"
        gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
        sleep 0.8
        got=$(dominant)
        is_palette "$attr" "$got" || fail "$c" "$attr: the next start opens in it" "most pixels are $got; bg $(token "$attr" --bg)"
        gui_quit
      done
      result "$c" "each palette kept in the file is the one the window opens in" "pass"
      ;;
    wrong)
      for wrong in '"sepia"' '3' '["dark"]'; do
        printf 'colors = %s\nline_wrap = false\n' "$wrong" > "$SETTINGS"
        gui_launch "$W/doc.md"
        gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
        gui_wait_until "the notice names the colors" gui_tree_has "could not be read: colors"
        gui_quit
        grep -qF "colors = $wrong" "$SETTINGS" || fail "$c" "$wrong: the file keeps what it said" "$(cat "$SETTINGS")"
      done
      result "$c" "a wrong value is named in the notice and kept in the file" "pass"
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
result "all" "${cases[*]}" "ok"
