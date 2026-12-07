#!/usr/bin/env bash
# RFC-064 §9e.7: no remote image is fetched until the reader presses "Load remote images".
#
#     bash scripts/gui/regress-remote-images.sh                 (OMRISS_BIN names the build)
#
# A local server (log_server.py) logs every connection that reaches it. The document holds the five
# image kinds: `http:`, `https:`, scheme-relative (`//host`), backslash (`\\host`) and a relative
# path. The log must be empty with the preview open and the images waiting, and filled after the
# button. It prints one RESULT line per step, and the log as it stood.
#
# **Run it on both scratch builds** (`build-remote-images.sh OUT_DIR local` and `... leak`): it must fail on
# each. `local` fails early, at the placeholder; `leak` draws every placeholder right and also emits the
# remote `<img>`, so only the log check goes red. A check no broken build fails proves nothing.
#
# Linux note: the page's own origin here is a custom scheme, so a scheme-relative or backslash image
# resolves against that and never reaches the server; on Windows the origin is http and it does. The
# log therefore proves `http:` and `https:` here, and `windows-checks.yml` proves all four there.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

gui_init
W="$OMRISS_GUI_WORK/remote-images"
rm -rf "$W"; mkdir -p "$W"
python3 -I "$GUI_DIR/log_server.py" "$W/port" "$W/requests.log" &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null; gui__cleanup' EXIT
gui_wait_until "the logging server is listening" test -s "$W/port"
PORT=$(cat "$W/port")
python3 -I -c 'import sys,binascii; open(sys.argv[1],"wb").write(binascii.unhexlify("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360f8cf00000301010018dd8db00000000049454e44ae426082"))' "$W/local.png"

# Four backslashes in the file are two in the destination: a backslash escapes in Markdown.
cat > "$W/doc.md" <<MD
# Images

An http image: ![an http image](http://127.0.0.1:$PORT/http.png)

An https image: ![an https image](https://127.0.0.1:$PORT/https.png)

A scheme-relative image: ![a scheme-relative image](//127.0.0.1:$PORT/scheme.png)

A backslash image: ![a backslash image](<\\\\\\\\127.0.0.1:$PORT\\backslash.png>)

A relative image: ![a relative image](local.png)
MD

log_lines() { grep -c . "$W/requests.log" 2>/dev/null || true; }
# A condition for `gui_wait_until`, which runs its command on every try: this reads the log each time.
# (`test "$(log_lines)" -gt 0` expanded the log once, before the first try, and then never changed.)
log_has_lines() { [ "$(log_lines)" -gt 0 ]; }
result() { printf 'RESULT %-28s %s\n' "$1" "$2"; }
fail() { result "$1" "FAIL: $2"; gui_shot "remote-images-FAIL"; log_dump; exit 1; }
# The tree reports the loaded sentence's own node as focused: exactly one focused node, a paragraph in the
# notice (a `status`, which AT-SPI calls a status bar) inside the Preview landmark. Its words are checked on
# the page by the steps around it; the focused node has no name of its own.
gui__sentence_focused() {
  local got; got=$(python3 -I "$GUI_DIR/atspi_focused.py" omriss --ancestors) || return 1
  [ "$(grep -c . <<<"$got")" = 1 ] \
    && grep -q "^\[paragraph\] '' < \[status bar\] '' < \[landmark\] 'Preview'" <<<"$got"
}
log_dump() { printf '  request log (%s lines):\n' "$(log_lines)"; sed 's/^/    /' "$W/requests.log"; }

gui_launch "$W/doc.md"
gui_wait_until "the section is open" gui_tree_has "Edit section text"
gui_press button 'Preview'
gui_wait_until "the preview is open" gui_tree_has "Source"
sleep 2   # a build that fetched the images would have done so by now

# 1. Waiting: the placeholders say so, in words, with each URL.
for url in "http://127.0.0.1:$PORT/http.png" "https://127.0.0.1:$PORT/https.png" "//127.0.0.1:$PORT/scheme.png"; do
  gui_tree_has "$url" || fail "placeholder shows the URL" "$url is not on the page as text"
done
gui_tree_has "an http image" || fail "placeholder shows the alt text" "no alt text on the page"
gui_tree_has "This preview has 4 remote images that were not loaded" || fail "the notice counts four" "$(gui_tree | grep -i 'remote image' | head -3)"
gui_tree_has "Load remote images" || fail "the button is there" "no button"
result "placeholders and notice" "pass (four remote images waiting, each URL shown)"
gui_shot "remote-images-waiting"

# 2. Waiting: nothing reached the server. Give a stray request time to arrive.
sleep 6
[ "$(log_lines)" = 0 ] || fail "no request while waiting" "$(log_lines) connection(s) reached the server"
result "no request while waiting" "pass (log empty after 6 s)"

# 3. The button: the images load, and the server is asked.
gui_press button 'Load remote images'
gui_wait_until "the notice says images are loaded" gui_tree_has "Remote images are loaded for this document."
gui_wait_until "the server was asked" log_has_lines
sleep 3
gui_tree_has "Remote image not loaded" && fail "images loaded" "a placeholder is still on the page"
gui_tree_has "Load remote images" && fail "the button is gone" "still there"
result "requests after the button" "pass ($(log_lines) connection(s))"
gui_shot "remote-images-loaded"
log_dump
grep -q 'GET /http.png' "$W/requests.log" || fail "the http image was asked for" "no GET /http.png"
grep -q 'x16\|\\x16' "$W/requests.log" && result "the https image" "its TLS hello reached the server"

# The sentence that replaced the button takes focus, because the button it replaced was pressed
# (RFC-064 §9f.2).
gui_wait_until "the loaded sentence has focus" gui__sentence_focused
result "focus after the button" "pass (the loaded sentence has focus: $(gui_focused | head -1))"

# 4. The choice is this document's, for this session: Back to the source and into the preview again
# keeps it (it is never written, RFC-064 §9e.4, so a new opening starts waiting: ui tests). The
# sentence is drawn again, and it does **not** take focus this time: nothing was pressed (§9f.2).
before=$(log_lines)
gui_press button 'Source'
gui_wait_until "back at the source" gui_tree_has "Edit section text"
gui_press button 'Preview'
gui_wait_until "the preview is open again" gui_tree_has "Remote images are loaded for this document."
sleep 1
gui_tree_has "Remote image not loaded" && fail "the choice is kept" "a placeholder is back after Back and Preview"
gui_tree_has "Load remote images" && fail "the choice is kept" "the button is back after Back and Preview"
gui__sentence_focused && fail "no claim without a press" "the loaded sentence took focus again: $(gui_focused | head -1)"
gui_shot "remote-images-reopened"
result "back and preview again" "pass (still loaded, no placeholder, no button; focus is $(gui_focused | head -1); log $before -> $(log_lines) lines)"
gui_quit
result "done" "ok"
