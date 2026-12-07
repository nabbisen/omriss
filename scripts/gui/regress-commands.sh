#!/usr/bin/env bash
# RFC-081 §8.2: a command in Quick Actions does what its name says, from Quick Actions.
#
#     bash scripts/gui/regress-commands.sh
#
# 0.18.1 listed Back, Forward and "Parent" (up one level) in Quick Actions with no handler: choosing
# them did nothing. Each is chosen here, from Quick Actions, with real keystrokes, and the change
# is read from the page.
#
#   1. Quick Actions does not list itself (§8.4).
#   2. Back, then Forward, then Parent, each from Quick Actions, each shown by what the page shows.
#   3. Save from Quick Actions writes the file (the one command that needs the page's text).
#   4. The keys: Esc goes up one level; Alt+Left and Alt+Right go back and forward.
#   5. Statistics from Quick Actions says its words in the status bar.
#
# Prints a RESULT line per step; a step that fails aborts the run (a finding).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
gui_init

W="$OMRISS_GUI_WORK/commands"
rm -rf "$W"; mkdir -p "$W"
doc="$W/doc.md"
printf '# One\n\nfirst body\n\n# Two\n\nsecond body\n' > "$doc"

result() { printf 'RESULT %-34s %s\n' "$1" "$2"; }
# A failed step is a finding and ends the run, unless KEEP_GOING is set: then every step is tried, so
# a build that is wrong in several places says so in all of them (the proof that this script can fail).
FAILED=0
pass() { result "$1" "pass"; }
fail() { result "$1" "FAIL: $2"; gui_shot "commands-FAIL"; FAILED=1; [ -n "${KEEP_GOING:-}" ] || exit 1; }
# Waits for the page to show something, without ending the run if it does not.
wait_for() { local until=$((SECONDS + 8)); until "$@"; do [ "$SECONDS" -ge "$until" ] && return 1; sleep 0.4; done; }
in_section() { gui_tree_has "Edit section text"; }
palette_closed() { ! gui_tree_has "[dialog] 'Quick Actions"; }
in_overview() { ! gui_tree_has "Edit section text"; }
type_() { gui_key --delay 60 "$@"; sleep 0.5; }

# Quick Actions: open it, type the filter, press Enter on the first row. $1 is what to type.
quick() {
  gui_key ctrl+p
  gui_wait_until "Quick Actions is open" gui_tree_has "[dialog] 'Quick Actions"
  gui_key --delay 60 $(sed 's/./& /g' <<<"$1")
  sleep 0.5
  gui_key Return
  gui_wait_until "Quick Actions is closed" palette_closed
  sleep 0.8
}

gui_launch "$doc"
# A document with sections opens in its first section.
gui_wait_until "the first section is open" in_section

# 1. It does not list itself.
gui_key ctrl+p
gui_wait_until "Quick Actions is open" gui_tree_has "[dialog] 'Quick Actions"
tree=$(gui_tree)
if ! grep -qF "[button] 'Save" <<<"$tree"; then fail "does not list itself" "the list is not there at all"
elif grep -qF "[button] 'Quick Actions" <<<"$tree"; then fail "does not list itself" "a row 'Quick Actions' is listed"
else pass "Quick Actions does not list itself"; fi
gui_key Escape
gui_wait_until "Quick Actions is closed" palette_closed
sleep 0.5

# 2. Parent, Back, Forward, from Quick Actions: each from a state set up with buttons (so each
# stands alone, and a command that does nothing cannot hide behind another's), each shown by what
# the page shows.
fresh() { gui_quit; gui_launch "$doc"; gui_wait_until "the first section is open" in_section; }
fresh
quick "Parent"
wait_for in_overview && pass "Parent / up one level (Quick Actions)" || fail "Parent" "still in the section"

fresh
gui_press button 'Up one level'
gui_wait_until "the overview is shown" in_overview
quick "Back"
wait_for in_section && pass "Back (Quick Actions)" || fail "Back" "still in the overview"

fresh
gui_press button 'Up one level'
gui_wait_until "the overview is shown" in_overview
gui_press button 'Back'
gui_wait_until "back in the section" in_section
quick "Forward"
wait_for in_overview && pass "Forward (Quick Actions)" || fail "Forward" "still in the section"

# 5. Statistics: words in the status bar.
quick "stat"
wait_for gui_tree_has " sections" && pass "Statistics (Quick Actions)" || fail "Statistics" "no counts in the status bar"

# 3. Save from Quick Actions.
fresh
gui_wait_until "a section is open" in_section
gui_focus_node entry 'Edit section text'; sleep 0.3
gui_key ctrl+End
type_ space A A A
quick "Save"
sleep 1.2
grep -qF " AAA" "$doc" && pass "Save (Quick Actions)" || fail "Save (Quick Actions)" "the file holds: $(head -c 80 "$doc")"

# 4. The keys.
gui_key Escape; sleep 1
in_overview && pass "Esc (up one level)" || fail "Esc" "still in the section"
gui_key alt+Left; sleep 1
in_section && pass "Alt+Left (Back)" || fail "Alt+Left" "not back in the section"
gui_key alt+Right; sleep 1
in_overview && pass "Alt+Right (Forward)" || fail "Alt+Right" "not forward in the overview"

gui_quit
[ "$FAILED" = 0 ] || { result "all" "FAILED"; exit 1; }
result "all" "ok"
