"""Find a node **inside one landmark** of a running application's AT-SPI tree, and print where it is or press it.

    python3 -I atspi_within.py omriss LANDMARK_NAME ROLE NAME box     X Y WIDTH HEIGHT, on the screen
    python3 -I atspi_within.py omriss LANDMARK_NAME ROLE NAME state   its state names, one line: focusable focused ...
    python3 -I atspi_within.py omriss LANDMARK_NAME ROLE NAME press   its default action, as an assistive technology does
    python3 -I atspi_within.py omriss LANDMARK_NAME ROLE NAME live    its `live` attribute (assertive, polite) or `-`

The landmark is the first node of role `landmark` whose name starts with LANDMARK_NAME; the node is the first one in
its subtree whose role is ROLE and whose name starts with NAME. For a name that more than one part of the window has
(RFC-080 section 15.9: the "Save As" of the toolbar and the one of a failed save's message): `atspi_extents.py` finds the
first in the tree, which is the toolbar's. Exit status 0 with the answer; 1 when there is no such landmark or node;
2 when the application is not on the accessibility bus. A QA tool, not shipped code.
"""
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

if len(sys.argv) != 6 or sys.argv[5] not in ("box", "state", "press", "live"):
    print("usage: atspi_within.py APP LANDMARK ROLE NAME box|state|press|live", file=sys.stderr)
    sys.exit(64)
app_name, landmark_name, role, name, what = sys.argv[1:6]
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


def search(node, wanted):
    if wanted(node):
        return node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is None:
            continue
        found = search(child, wanted)
        if found is not None:
            return found
    return None


landmark = search(
    app, lambda n: n.get_role_name() == "landmark" and (n.get_name() or "").startswith(landmark_name)
)
if landmark is None:
    sys.exit(1)
node = search(
    landmark, lambda n: n.get_role_name() == role and (n.get_name() or "").startswith(name)
)
if node is None:
    sys.exit(1)

if what == "box":
    box = node.get_extents(Atspi.CoordType.SCREEN)
    print(box.x, box.y, box.width, box.height)
elif what == "state":
    states = node.get_state_set().get_states()
    print(" ".join(sorted(s.value_nick for s in states)))
elif what == "live":
    # The attribute a screen reader's live region is told by: on the node, or on the container that holds it.
    attrs = node.get_attributes() or {}
    print(attrs.get("live") or attrs.get("container-live") or "-")
else:
    if "Action" not in node.get_interfaces() or Atspi.Action.get_n_actions(node) < 1:
        sys.exit(1)
    sys.exit(0 if Atspi.Action.do_action(node, 0) else 1)
