"""Print what is selected in a text field of a running application, as the accessibility tree says it.

    python3 -I atspi_selection.py omriss ROLE NAME     START END TEXT      (the first selection; `none` when there is none)

The first node whose role is ROLE and whose name starts with NAME, which must list the Text interface (only such an object is asked
for a selection: task 034). What a person has selected with the mouse in the Writing Area, read from outside (RFC-092 section 12.4.1).
Exit status 0 with the answer; 1 when there is no such node, or it has no text; 2 when the application is not on the accessibility
bus. Read-only. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 4:
    print("usage: atspi_selection.py APP ROLE NAME", file=sys.stderr)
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
if node is None or "Text" not in node.get_interfaces():
    sys.exit(1)
if Atspi.Text.get_n_selections(node) < 1:
    print("none")
    sys.exit(0)
r = Atspi.Text.get_selection(node, 0)
print(r.start_offset, r.end_offset, repr(Atspi.Text.get_text(node, r.start_offset, r.end_offset)))
