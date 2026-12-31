"""Where a phrase of a running application's page is, on the screen, and where it stands in the tree.

    python3 -I atspi_where.py omriss PHRASE         prints:  X Y W H PLACE    (the first character of the phrase; its place in tree order)

Every node that lists the Text interface is asked for its whole text (only such an object is asked for its characters: task 034). The
phrase's first character is asked for its box on the screen. The place is the node's number in tree order times 100000, plus the
phrase's offset in that node's text (the page's words may all be in one node: then the offset tells their order). A node that is no larger than 2 pixels (the announcer, out of sight) is not a
place. Exit status 0 when found; 1 when not; 2 when the application is not on the accessibility bus. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 3:
    print("usage: atspi_where.py APP PHRASE", file=sys.stderr)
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

ordinal = 0


def walk(node):
    global ordinal
    ordinal += 1
    yield ordinal, node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            yield from walk(child)


for number, node in walk(app):
    if "Text" not in node.get_interfaces():
        continue
    n = Atspi.Text.get_character_count(node)
    if not n:
        continue
    at = Atspi.Text.get_text(node, 0, n).find(phrase)
    if at < 0:
        continue
    box = Atspi.Text.get_character_extents(node, at, Atspi.CoordType.SCREEN)
    if box.width <= 2 and box.height <= 2:
        continue
    print(f"{box.x} {box.y} {box.width} {box.height} {number * 100000 + at}")
    sys.exit(0)
sys.exit(1)
