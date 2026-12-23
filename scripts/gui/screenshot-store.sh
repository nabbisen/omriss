#!/usr/bin/env bash
# The store screenshots (RELEASE_CHECKLIST, "A fresh screenshot"; RFC-072 §10; RFC-074 §17): what GNOME Software, KDE Discover
# and Flathub's page show of the release candidate, `docs/assets/screenshot-01.png` to `-03.png`.
#
#     OMRISS_BIN=target/release/omriss bash scripts/gui/screenshot-store.sh
#
# English, the Light palette, the default text size and window (1080x720), the repository's own fixture
# `crates/core/tests/fixtures/academic-paper.md` open (no personal content). The file is copied to /tmp/omriss-shot/, so the
# path in the status bar is a short one with no user name in it. Three pictures, in this order:
#
#   1  the section "1 Introduction" in the Writing Area, with the Document Map
#   2  the Settings dialog, scrolled so that no line is cut at an edge (RFC-074 §23.1): the text size and the colors
#   3  the Preview of the section "3 The Source Preservation Invariant" (bold and italic text)
#
# They are written to `.git-exclude/tmp/gui/evidence/store-screenshot-01.png` … `-03.png`; look at each, then copy them to
# `docs/assets/`. The MetaInfo's three `<screenshot>` entries carry their captions.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gui_init
CONF="$OMRISS_GUI_WORK/xdg/config/omriss"
rm -rf "$CONF"; mkdir -p "$CONF"
printf 'language = "en"\ncolors = "light"\n' > "$CONF/settings.toml"
DIR=/tmp/omriss-shot
rm -rf "$DIR"; mkdir -p "$DIR"
cp "$GUI_REPO/crates/core/tests/fixtures/academic-paper.md" "$DIR/academic-paper.md"
OMRISS_GUI_THEME=light gui_launch "$DIR/academic-paper.md"
gui_wait_until "the document is open" gui_tree_has "[landmark] 'Document Map'"
sleep 1

# 1 — the Writing Area and the Document Map
gui_press button '1 Introduction' || gui_abort "no row for 1 Introduction"
gui_wait_until "the section is in the Writing Area" gui_tree_has "[heading] '1 Introduction"
sleep 1.5
gui_shot store-screenshot-01

# 3 — the Preview of a section (taken before 2: with a dialog closed, the Document Map's rows are not buttons again for a while)
# The Document Map's rows are one node once a section is open; the Writing Area's cards of the document are buttons.
gui_press button 'Up one level' || gui_abort "no way up from the section"
gui_wait_until "the document's sections are listed" gui_tree_has "[button] '3 The Source Preservation Invariant"
gui_press button '3 The Source Preservation Invariant' || gui_abort "no card for section 3"
gui_wait_until "the section is in the Writing Area" gui_tree_has "[heading] '3 The Source Preservation Invariant"
sleep 1
gui_press button 'Preview' || gui_abort "no Preview button"
gui_wait_until "the Preview is open" gui_tree_has "[landmark] 'Preview'"
sleep 1.5
gui_shot store-screenshot-03

# 2 — Settings, over the same window
gui_press button 'Settings' || gui_abort "no Settings button"
gui_wait_until "Settings is open" gui_tree_has "[dialog] 'Settings"
sleep 1.5
# RFC-074 §23.1: the dialog is taller than the window (1080x720), so it is scrolled, and no line may be cut at an edge. Three
# wheel ticks (80 px each, 240 px) put the top edge in the gap above the "Text size" group and the bottom edge below the
# "Reset to defaults" button: the Language group and the heading are above the picture, the "Close" button below it. The
# scroll is by the wheel over the dialog, so it needs the private display; the picture is looked at before it is kept.
gui__private || gui_abort "the scrolled Settings picture needs the private display (a wheel over the dialog)"
DISPLAY=$OMRISS_GUI_DISPLAY xdotool mousemove --window "$GUI_X_WINDOW" 540 400 click --repeat 3 --delay 150 5
sleep 1.5
gui_shot store-screenshot-02
gui_quit >/dev/null
rm -rf "$DIR"
