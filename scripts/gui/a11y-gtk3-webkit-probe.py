"""A bare GTK 3 window with a WebKitGTK 4.1 web view and a little page: nothing of omriss, wry or tao.

Run by `measure-flatpak-a11y-cause.sh` on the host and inside omriss's sandbox, to tell what the accessible tree of any
GTK 3 + WebKitGTK program has there. `PROGRAM_NAME`, when given, is what the program is called for GLib (`g_set_prgname`).
"""
import os
import sys

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("WebKit2", "4.1")
from gi.repository import GLib, Gtk, WebKit2  # noqa: E402

if os.environ.get("PROGRAM_NAME"):
    GLib.set_prgname(os.environ["PROGRAM_NAME"])

window = Gtk.Window(title="Probe")
view = WebKit2.WebView()
view.load_html("<h1>Hello control</h1><button>Press me</button><p>Some paragraph text.</p>", None)
window.add(view)
window.set_default_size(700, 450)
window.connect("destroy", Gtk.main_quit)
window.show_all()
Gtk.main()
sys.exit(0)
