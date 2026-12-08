#!/usr/bin/env bash
# RFC-083 §10: settings are never lost silently. Three damaged settings files, each started, read, used
# and restarted in the real application:
#
#     bash scripts/gui/regress-settings.sh [damaged|repaired|unreadable]...      (all three by default)
#
#   damaged     the file is not TOML. The notice says the old file is kept as settings.toml.bak, whose bytes are
#               the damaged ones; opening a document and hiding the map (the two writes that used to destroy
#               everything) leave it so; the notice is dismissed; a restart has no notice and remembers the map.
#   repaired    TOML with a wrong text size. The notice names it; the other values (line wrapping, a chosen
#               language that wins over the computer's, a key from a newer omriss) are kept through the same two
#               actions; **the wrong value stays in the file as written** (RFC-083 §11.2), so the notice is there
#               at the restart too: true each time.
#   unreadable  mode 000. The notice says what is changed is used now and saved when the file can be read again; the
#               file's bytes are unchanged after the same two actions, and nothing was moved. Then the file can be
#               read again (mode 644) and the next change writes it, with the document opened meanwhile in its recent
#               list (an earlier change that nothing later replaces) and the values it held; the notice becomes the
#               one about the next start (RFC-083 §12.2, §13.2, §13.5). (Skipped when the user can read anything.)
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

LANG_WAS=$OMRISS_GUI_LANG
cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(damaged repaired unreadable)
gui_init
W="$OMRISS_GUI_WORK/settings"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
SETTINGS="$CONF/settings.toml"
rm -rf "$W"; mkdir -p "$W"
printf '# Notes\n\nSome words.\n' > "$W/doc.md"

# The whole text of the page (the accessible tree truncates text; this does not).
page() { python3 -W ignore -I "$GUI_DIR/atspi_text.py" omriss section ''; }
page_has() { local t; t=$(page 2>/dev/null) || return 1; grep -qF -- "$1" <<<"$t"; }
# page_lacks TEXT — the page was read, it is the application's page (it holds the document's title), and
# TEXT is not on it. `page_has X && fail` passed when the page could not be read at all: an absence is
# only shown on a page that was read (RFC-083 §11.6).
page_lacks() {
  local t; t=$(page 2>/dev/null) || return 1
  grep -qF -- "Notes" <<<"$t" || return 1
  ! grep -qF -- "$1" <<<"$t"
}

result() { printf 'RESULT %-12s %-46s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "settings-FAIL-$1"; exit 1; }
chmod_back() { chmod 644 "$SETTINGS" 2>/dev/null || true; }
trap 'chmod_back; gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; }
toml_ok() { python3 -I -c 'import sys,tomllib; tomllib.load(open(sys.argv[1],"rb"))' "$1"; }
toml_get() { python3 -I -c 'import sys,tomllib; d=tomllib.load(open(sys.argv[1],"rb")); v=d.get(sys.argv[2]); print("<absent>" if v is None else str(v).lower())' "$1" "$2"; }

# The two writes that used to destroy a damaged file: opening a document (it was already opened at launch) and
# hiding the map.
hide_the_map() {
  gui_press button 'Hide Document Map'
  gui_wait_until "the map is hidden" gui_tree_has "Show Document Map"
}

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    damaged)
      printf 'recent_files = [ "/mine.md" \n[[[ not toml \xff\n' > "$SETTINGS"
      cp "$SETTINGS" "$W/damaged.bytes"
      ;;
    repaired)
      printf 'font_size = "huge"\nline_wrap = false\nlanguage = "en"\nfuture_key = "from a newer omriss"\n' > "$SETTINGS"
      export OMRISS_GUI_LANG=ja_JP.UTF-8   # the computer says Japanese; the file says English, and wins
      ;;
    unreadable)
      printf 'font_size = 30\nrecent_files = [ "/mine.md" ]\n' > "$SETTINGS"
      cp "$SETTINGS" "$W/unreadable.bytes"
      chmod 000 "$SETTINGS"
      if cat "$SETTINGS" >/dev/null 2>&1; then result "$c" "skipped" "this user can read a mode 000 file"; chmod_back; continue; fi
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac

  gui_launch "$W/doc.md"
  case "$c" in
    damaged)
      page_has "could not be read, so omriss is using its starting settings" || fail "$c" "the notice" "it is not on the page"
      page_has "settings.toml.bak" || fail "$c" "the notice gives the backup's path" "no path"
      cmp -s "$CONF/settings.toml.bak" "$W/damaged.bytes" || fail "$c" ".bak holds the damaged bytes" "it differs"
      toml_ok "$SETTINGS" || fail "$c" "the new file is TOML" "it is not"
      result "$c" "notice, and the old bytes are in .bak" "pass"
      hide_the_map
      cmp -s "$CONF/settings.toml.bak" "$W/damaged.bytes" || fail "$c" ".bak after the two actions" "it changed"
      [ "$(toml_get "$SETTINGS" document_map_visible)" = false ] || fail "$c" "the map choice was saved" "$(cat "$SETTINGS")"
      result "$c" "open + hide the map leave .bak whole" "pass"
      gui_shot "settings-damaged-notice"
      gui_press button 'Dismiss'

      page_has "Notes" || fail "$c" "the page can be read" "no page text"
      page_lacks "could not be read, so omriss" || fail "$c" "dismissed" "the notice is still there (or the page cannot be read)"
      result "$c" "dismissed" "pass"
      gui_quit
      gui_launch "$W/doc.md"
      page_has "Notes" || fail "$c" "the page can be read" "no page text"
      page_lacks "could not be read" || fail "$c" "restart is clean" "a notice came back (or the page cannot be read)"
      gui_tree_has "Show Document Map" || fail "$c" "the map is still hidden" "it is shown"
      result "$c" "restart: no notice, the map choice kept" "pass"
      ;;
    repaired)
      page_has "Some of your settings could not be read: text size" || fail "$c" "the notice names the value" "$(page | head -c 300)"
      gui_tree_has "Open…" || fail "$c" "the language the file chose (English) wins over the computer's (Japanese)" "the toolbar is not English"
      result "$c" "notice names text size; the chosen language wins" "pass"
      hide_the_map
      [ "$(toml_get "$SETTINGS" line_wrap)" = false ] || fail "$c" "line_wrap kept" "$(cat "$SETTINGS")"
      [ "$(toml_get "$SETTINGS" language)" = en ] || fail "$c" "language kept" "$(cat "$SETTINGS")"
      [ "$(toml_get "$SETTINGS" future_key)" = "from a newer omriss" ] || fail "$c" "the unknown key kept" "$(cat "$SETTINGS")"
      [ "$(toml_get "$SETTINGS" font_size)" = huge ] || fail "$c" "the wrong value stays as written" "$(cat "$SETTINGS")"
      result "$c" "other values, the unknown key and the wrong value kept" "pass"
      gui_press button 'Dismiss'
      gui_quit
      gui_launch "$W/doc.md"
      page_has "Some of your settings could not be read: text size" || fail "$c" "the notice is true at every start while the file holds it" "$(page | head -c 300)"
      result "$c" "restart: the notice again (the file still holds it)" "pass"
      export OMRISS_GUI_LANG=$LANG_WAS
      ;;
    unreadable)
      page_has "saved when omriss can read the file again" || fail "$c" "the notice says what is changed waits to be saved" "$(page | head -c 300)"
      page_lacks "this session" || fail "$c" "it does not say that nothing is saved in this session" "the old words are on the page (or the page cannot be read)"
      page_lacks "could not set it aside" || fail "$c" "a file that could not be read is not said to be 'not set aside'" "the could-not-move words are on the page (or the page cannot be read)"
      result "$c" "notice: what is changed waits for the file" "pass"
      hide_the_map
      chmod_back
      cmp -s "$SETTINGS" "$W/unreadable.bytes" || fail "$c" "the file is as it was" "it changed"
      [ ! -e "$CONF/settings.toml.bak" ] || fail "$c" "nothing was moved" ".bak exists"
      result "$c" "the file is untouched after open + hide" "pass"
      # The file can be read again: the next change is written, with what was changed before it.
      chmod_back
      gui_press button 'Show Document Map'
      gui_wait_until "the map is shown" gui_tree_has "Hide Document Map"
      gui_wait_until "the file was written" grep -q 'document_map_visible' "$SETTINGS"
      [ "$(toml_get "$SETTINGS" font_size)" = 30 ] || fail "$c" "what the file held is kept" "$(cat "$SETTINGS")"
      grep -q '/mine.md' "$SETTINGS" || fail "$c" "the recent file the file held is kept" "$(cat "$SETTINGS")"
      grep -q 'doc.md' "$SETTINGS" || fail "$c" "the document opened while the file could not be read is in its recent list" "$(cat "$SETTINGS")"
      gui_wait_until "the notice about the next start" page_has "omriss can read your settings file again and saved your change to it"
      page_has "The other settings in it are kept and are used the next time omriss starts" || fail "$c" "it says when the other settings are used" "$(page | head -c 400)"
      page_lacks "saved when omriss can read the file again" || fail "$c" "the old notice goes" "it is still on the page (or the page cannot be read)"
      result "$c" "readable again: written with the earlier open; the notice says the rest waits" "pass"
      ;;
  esac
  gui_quit
done
result "all" "${cases[*]}" "ok"
