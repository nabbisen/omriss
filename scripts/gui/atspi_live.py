"""List the live regions of a running application's page, and the words each holds, as the accessibility tree says it.

    python3 -I atspi_live.py omriss                 one line per live region:  live=assertive role=notification words='...'

A live region is a node whose own `live` attribute is set (`polite` or `assertive`); the words are the text of every node under it that lists
the Text interface (only such an object is asked for its characters: task 034), in tree order, joined by one space. Exit status 0 when at least
one was found; 1 when there is none; 2 when the application is not on the accessibility bus. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 2:
    print("usage: atspi_live.py APP", file=sys.stderr)
    sys.exit(64)
Atspi.init()
desktop = Atspi.get_desktop(0)
app = None
for i in range(desktop.get_child_count()):
    candidate = desktop.get_child_at_index(i)
    if candidate is not None and sys.argv[1].lower() in (candidate.get_name() or "").lower():
        app = candidate
        break
if app is None:
    sys.exit(2)


def words_under(node):
    """A node that lists Text has the words of everything under it in its own text: it is not entered. Others are."""
    if "Text" in node.get_interfaces():
        n = Atspi.Text.get_character_count(node)
        if n:
            return [Atspi.Text.get_text(node, 0, n)]
    out = []
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            out.extend(words_under(child))
    return out


found = 0


def walk(node):
    global found
    try:
        attrs = node.get_attributes() or {}
    except Exception:  # noqa: BLE001
        attrs = {}
    live = attrs.get("live")
    if live in ("polite", "assertive"):
        found += 1
        words = " ".join(" ".join(w.split()) for w in words_under(node) if w.strip())
        print(f"live={live} role={node.get_role_name()} words={words!r}")
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            walk(child)


walk(app)
sys.exit(0 if found else 1)
