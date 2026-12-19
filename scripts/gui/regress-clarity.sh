#!/usr/bin/env bash
# RFC-080 section 5.4 (0.19.0 item 10, PR 5): the clarity rules, in the real application.
#
#     bash scripts/gui/regress-clarity.sh [targets|dismiss]...        (both by default)
#
#   targets  every control the page offers is a target of at least 32 px (at 100 %), read from the accessibility
#            tree: Save, Open, Settings, Search and Up one level, each as tall as a finger needs.
#   dismiss  a save that fails (the folder is read-only) says so beside the work with a Dismiss button, and the
#            message stays until it is pressed: it does not go away by itself, and Dismiss clears it.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

cases=("$@"); [ ${#cases[@]} -gt 0 ] || cases=(targets dismiss)
gui_init
W="$OMRISS_GUI_WORK/clarity"
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
chmod -R u+w "$W" 2>/dev/null || true
rm -rf "$W"; mkdir -p "$W/ro"
printf '# One\n\nbody of the first section\n\n## Inside\n\nmore\n' > "$W/doc.md"
cp "$W/doc.md" "$W/ro/doc.md"

result() { printf 'RESULT %-8s %-62s %s\n' "$1" "$2" "$3"; }
fail() { result "$1" "$2" "FAIL: $3"; gui_shot "clarity-FAIL-$1"; exit 1; }
trap 'chmod -R u+w "$W" 2>/dev/null; gui__cleanup' EXIT
fresh_config() { rm -rf "$CONF"; mkdir -p "$CONF"; printf 'language = "en"\n' > "$CONF/settings.toml"; }

for c in "${cases[@]}"; do
  fresh_config
  case "$c" in
    targets)
      gui_launch "$W/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      for spec in "Save" "Open" "Settings" "Search" "Up one level"; do
        size=$(python3 -W ignore -I "$GUI_DIR/atspi_extents.py" omriss button "$spec") || fail "$c" "'$spec' is on the page" "not found: $(gui_tree | grep -F '[button]' | head -12 | tr '\n' ' ')"
        h=${size##* }; w=${size%% *}
        [ "$h" -ge 32 ] && [ "$w" -ge 32 ] || fail "$c" "'$spec' is at least 32 px each way" "it is ${w}x${h}"
        result "$c" "'$spec' is ${w}x${h} px (at least 32 each way)" "pass"
      done
      gui_quit
      ;;
    dismiss)
      chmod u+w "$W/ro"
      gui_launch "$W/ro/doc.md"
      gui_wait_until "the page is there" gui_tree_has "[button] 'Save"
      gui_type_into entry 'Edit section text' "changed text"
      chmod a-w "$W/ro"
      gui_press button 'Save'
      gui_wait_until "the failed save is said, with a Dismiss button" gui_tree_has "[button] 'Dismiss"
      gui_tree_has "[button] 'Dismiss" || fail "$c" "the failed save has a Dismiss button" "$(gui_tree | grep -F '[button]' | tr '\n' ' ')"
      sleep 6
      gui_tree_has "[button] 'Dismiss" || fail "$c" "the message stays until it is dismissed" "it went by itself"
      result "$c" "a failed save says so and stays 6 s later, with a Dismiss button" "pass"
      gui_press button 'Dismiss'
      gui_wait_until "the message is gone" bash -c '! python3 -I "'"$GUI_DIR"'/atspi_probe.py" omriss | grep -qF "[button] '"'"'Dismiss"'
      result "$c" "Dismiss clears it" "pass"
      chmod u+w "$W/ro"
      gui_quit
      ;;
    *) echo "unknown case: $c" >&2; exit 2 ;;
  esac
done
