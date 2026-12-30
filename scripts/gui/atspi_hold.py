"""Be one accessibility client for as long as this runs: what an assistive technology is to the application.

    python3 -I atspi_hold.py &

It connects to the accessibility registry and registers for one event, so the application's accessibility bridge has a client for as long as
this lives. A run with no client at all is not a session RFC-080 is for, and in it GTK 3 can crash while a key is dispatched (task 032: the
bridge removes its key listener when the last client leaves, in the middle of a key press). Prints "held" once it is registered, then waits for
SIGTERM. Read-only. A QA tool, not shipped code.
"""
import signal

import gi

gi.require_version("Atspi", "2.0")
gi.require_version("GLib", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

Atspi.init()
listener = Atspi.EventListener.new(lambda event: None)
# One rare event: the bridge counts a client by what it asked to hear, and a client that asked to hear what a page says all the time (the
# caret, the focus, the children) slows the application and every step of a run down more than a run needs. A window being activated
# happens a few times in a run. (With this one the entry reproducer of task 033 crashed 0 times in 60 runs, with readers coming and going.)
listener.register("window:activate")
loop = GLib.MainLoop()
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, loop.quit)
GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGINT, loop.quit)
print("held", flush=True)
loop.run()
