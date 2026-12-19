"""Print the size of a node of a running application's AT-SPI tree, as `WIDTH HEIGHT` in screen pixels.

    python3 -I atspi_extents.py omriss ROLE NAME [box]

With `box` it prints `X Y WIDTH HEIGHT`: where the node is on the screen, too (what a script needs to look at
the pixels of one part of a screenshot).

The first node whose role is `ROLE` (as `atspi_probe.py` prints it, `button`, `radio button`, ...) and whose
name starts with `NAME`. Exit status 0 with the size; 1 when there is no such node; 2 when the application
is not on the accessibility bus. What a script needs to say that a text size made the controls larger: the
button is wider and taller than it was. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) not in (4, 5):
    print("usage: atspi_extents.py APP ROLE NAME [box]", file=sys.stderr)
    sys.exit(64)
app_name, role, name = sys.argv[1:4]
with_position = len(sys.argv) == 5 and sys.argv[4] == "box"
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


def search(node):
    if node.get_role_name() == role and (node.get_name() or "").startswith(name):
        return node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is None:
            continue
        found = search(child)
        if found is not None:
            return found
    return None


node = search(app)
if node is None:
    sys.exit(1)
box = node.get_extents(Atspi.CoordType.SCREEN)
print(*((box.x, box.y) if with_position else ()), box.width, box.height)
