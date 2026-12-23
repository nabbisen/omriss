#!/usr/bin/env bash
# The store screenshot (RELEASE_CHECKLIST, "A fresh screenshot"; RFC-072 §10): what GNOME Software, KDE Discover and the
# AppStream metainfo show of the release candidate, `docs/assets/screenshot-01.png`.
#
#     OMRISS_BIN=target/release/omriss bash scripts/gui/screenshot-store.sh
#
# English, the Light palette, the default text size and window (1080x720), the repository's own fixture
# `crates/core/tests/fixtures/academic-paper.md` open, the section "1 Introduction" in the Writing Area, with the Document
# Map. The file is copied to /tmp/omriss-shot/, so the path in the status bar is a short one with no user name in it.
# The picture is written to `.git-exclude/tmp/gui/evidence/store-screenshot.png`; copy it to `docs/assets/` after looking
# at it.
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
gui_press button '1 Introduction' || gui_abort "no row for 1 Introduction"
gui_wait_until "the section is in the Writing Area" gui_tree_has "[heading] '1 Introduction"
sleep 1.5
gui_shot store-screenshot
gui_quit >/dev/null
rm -rf "$DIR"
