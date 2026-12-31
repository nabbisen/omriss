"""Exit 0 when some text of a running application's page holds a phrase, as the accessibility tree says it.

    python3 -I atspi_has_text.py omriss PHRASE

Every node that lists the Text interface is asked for its whole text (only such an object is asked for its characters: task 034), not
the first 160 characters that `atspi_probe.py` prints: a message that stands further down the page (RFC-080 section 15.1 item 4: in
the Writing Area's column, after the Map and the breadcrumb) has its words in the page's text, not in a node of its own.
Exit status 0 when found; 1 when not; 2 when the application is not on the accessibility bus. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 3:
    print("usage: atspi_has_text.py APP PHRASE", file=sys.stderr)
    sys.exit(64)
app_name, phrase = sys.argv[1:3]
Atspi.init()
desktop = Atspi.get_desktop(0)
app = None
for i in range(desktop.get_child_count()):
    candidate = desktop.get_child_at_index(i)
    if candidate is not None and app_name.lower() in (candidate.get_name() or "").lower():
        app = candidate
        break
if app is None:
    sys.exit(2)


def walk(node):
    yield node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            yield from walk(child)


for node in walk(app):
    if "Text" not in node.get_interfaces():
        continue
    n = Atspi.Text.get_character_count(node)
    if n and phrase in Atspi.Text.get_text(node, 0, n):
        sys.exit(0)
sys.exit(1)
