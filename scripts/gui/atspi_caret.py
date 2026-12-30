"""Print where the caret of one node in a running application's AT-SPI tree is, and how long its text is.

    python3 -I atspi_caret.py omriss entry 'Edit section text'      ->  "11 11"

Matches the first node whose role equals ROLE and whose accessible name starts with NAME, the same rule as
`atspi_text.py` and `atspi_act.py`. The two numbers are the caret's offset and the text's length in characters, so a
caret at the end is two equal numbers (RFC-090 §22: a script waits for it instead of assuming that a key moved it).

Exit status: 0 when the node was found, 1 when no node matched, 2 when the application is not on the accessibility bus.
Read-only. A QA tool, not shipped code.
"""
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

pos = [a for a in sys.argv[1:] if not a.startswith("--")]
if len(pos) != 3:
    print(__doc__.strip().splitlines()[0], file=sys.stderr)
    print("usage: atspi_caret.py APP ROLE NAME_PREFIX", file=sys.stderr)
    sys.exit(64)
app_name, role, name = pos
Atspi.init()


def walk(node):
    yield node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            yield from walk(child)


def find_app():
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is not None and app_name.lower() in (app.get_name() or "").lower():
            return app
    return None


deadline = time.time() + 10
app = find_app()
while app is None and time.time() < deadline:
    time.sleep(0.25)
    app = find_app()
if app is None:
    print(f"NOT ON THE ACCESSIBILITY BUS: {app_name!r}", file=sys.stderr)
    sys.exit(2)

for node in walk(app):
    if node.get_role_name() == role and (node.get_name() or "").startswith(name):
        # Only an object that lists the Text interface is asked for its caret and characters (task 034).
        if "Text" not in node.get_interfaces():
            print(f"NO TEXT: role={role!r} name {name!r} is not a text object", file=sys.stderr)
            sys.exit(1)
        print(Atspi.Text.get_caret_offset(node), Atspi.Text.get_character_count(node))
        sys.exit(0)

print(f"NO MATCH: role={role!r} name starts with {name!r}", file=sys.stderr)
sys.exit(1)
