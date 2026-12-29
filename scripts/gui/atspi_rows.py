"""Print where every node of a running application's AT-SPI tree with a given role and name is on the screen.

    python3 -I atspi_rows.py omriss ROLE NAME

One line for each node whose role is `ROLE` (as `atspi_probe.py` prints it, `combo box`, `button`, ...) and whose name
starts with `NAME` (empty: any), in the order of the tree: `X Y WIDTH HEIGHT`, in screen pixels. `atspi_extents.py`
answers for the first such node only; the Document Map's rows all have one name (their section-actions buttons), and
a script that presses and drags them needs where each one is. Exit status 0 with at least one line; 1 with none; 2
when the application is not on the accessibility bus. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 4:
    print("usage: atspi_rows.py APP ROLE NAME", file=sys.stderr)
    sys.exit(64)
app_name, role, name = sys.argv[1:4]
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

found = []


def walk(node):
    if node.get_role_name() == role and (node.get_name() or "").startswith(name):
        box = node.get_extents(Atspi.CoordType.SCREEN)
        found.append((box.x, box.y, box.width, box.height))
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            walk(child)


walk(app)
for box in found:
    print(*box)
sys.exit(0 if found else 1)
