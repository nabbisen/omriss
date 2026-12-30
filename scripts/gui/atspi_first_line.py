"""Print how many characters the visual line that holds the 11th character of a text field has, and how many it holds in all.

    python3 -I atspi_first_line.py omriss entry 'Edit section text'

A field that wraps shows a long line as several visual lines, so one of them is short; a field that does
not wrap shows the line whole. This is what `regress-settings.sh dialog` asks to see "Wrap long lines" take
effect in the real application, with the real WebKit layout (RFC-083 section 15, item 2).

Prints `LINE=<n> ALL=<m>`. Matches the node as `atspi_text.py` does. Exit status: 0 when read, 1 when no
node matched, 2 when the application is not on the accessibility bus. Read-only. A QA tool, not shipped code.
"""
import sys
import time

import warnings

import gi

warnings.simplefilter("ignore", DeprecationWarning)

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

pos = [a for a in sys.argv[1:] if not a.startswith("--")]
if len(pos) != 3:
    print("usage: atspi_first_line.py APP ROLE NAME_PREFIX", file=sys.stderr)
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
        # Only an object that lists the Text interface is asked for its characters (task 034).
        if "Text" not in node.get_interfaces():
            print(f"NO TEXT: role={role!r} name {name!r} is not a text object", file=sys.stderr)
            sys.exit(1)
        total = Atspi.Text.get_character_count(node)
        # The first visual line: the text from offset 0 to the end of its line.
        first = Atspi.Text.get_text_at_offset(node, 10, Atspi.TextBoundaryType.LINE_START)
        print(f"LINE={len(first.content.rstrip(chr(10)))} ALL={total}")
        if "--raw" in sys.argv:
            print(repr(first.content), first.start_offset, first.end_offset)
        sys.exit(0)
print(f"no {role} named {name!r}", file=sys.stderr)
sys.exit(1)
