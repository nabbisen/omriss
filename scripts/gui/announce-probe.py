"""A bare GTK 3 window (nothing of omriss) that raises AT-SPI announcements on its own accessible, 4 s apart, to see what Orca does with each.

Run by `measure-shell-announce.sh`. ATK 2.50 has the `notification` signal on an AtkObject (message, AtkLive politeness) and an older `announcement`
signal (message). at-spi2-atk turns them into `object:announcement` (with the politeness) on the accessibility bus.
"""
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("Atk", "1.0")
from gi.repository import Atk, GLib, Gtk  # noqa: E402

win = Gtk.Window(title=sys.argv[3] if len(sys.argv) > 3 else "Announce probe")
win.set_default_size(400, 200)
box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
label = Gtk.Label(label="Announce probe")
entry = Gtk.Entry()
box.add(label)
box.add(entry)
win.add(box)
win.connect("destroy", Gtk.main_quit)
win.show_all()
acc = win.get_accessible()

steps = [
    ("notification-polite", lambda: acc.emit("notification", "FORM-notification-polite words", int(Atk.Live.POLITE))),
    ("notification-assertive", lambda: acc.emit("notification", "FORM-notification-assertive words", int(Atk.Live.ASSERTIVE))),
    ("announcement-old", lambda: acc.emit("announcement", "FORM-announcement-old words")),
    ("notification-on-label", lambda: label.get_accessible().emit("notification", "FORM-notification-on-label words", int(Atk.Live.POLITE))),
]
first = int(sys.argv[1]) if len(sys.argv) > 1 else 6000
gap = int(sys.argv[2]) if len(sys.argv) > 2 else 4000


def run(i):
    if i >= len(steps):
        GLib.timeout_add(3000, Gtk.main_quit)
        return False
    name, fn = steps[i]
    print("step", i, name, flush=True)
    fn()
    GLib.timeout_add(gap, run, i + 1)
    return False


GLib.timeout_add(first, run, 0)
print("probe-ready", flush=True)
Gtk.main()
