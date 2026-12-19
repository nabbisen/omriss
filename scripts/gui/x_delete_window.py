"""Ask one X11 window to close, the way a window manager's close button does: a `WM_DELETE_WINDOW`
client message (ICCCM 4.2.8.1). The program decides what to do with it; omriss sees a close request.

    DISPLAY=:2 python3 -I x_delete_window.py WINDOW_ID

There is no window manager in the harness's private session, so `xdotool windowquit` (which asks the window
manager) does nothing there. Uses libX11 through ctypes; no other package. A QA tool, not shipped code.
"""
import ctypes
import ctypes.util
import os
import sys

if len(sys.argv) != 2:
    print("usage: x_delete_window.py WINDOW_ID", file=sys.stderr)
    sys.exit(64)
window = int(sys.argv[1], 0)

name = ctypes.util.find_library("X11")
if not name:
    print("libX11 not found", file=sys.stderr)
    sys.exit(2)
x11 = ctypes.CDLL(name)
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
x11.XInternAtom.restype = ctypes.c_ulong
x11.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
x11.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_long, ctypes.c_void_p]
x11.XFlush.argtypes = [ctypes.c_void_p]
x11.XCloseDisplay.argtypes = [ctypes.c_void_p]


class ClientMessage(ctypes.Structure):
    _fields_ = [
        ("type", ctypes.c_int),
        ("serial", ctypes.c_ulong),
        ("send_event", ctypes.c_int),
        ("display", ctypes.c_void_p),
        ("window", ctypes.c_ulong),
        ("message_type", ctypes.c_ulong),
        ("format", ctypes.c_int),
        ("data", ctypes.c_long * 5),
    ]


class Event(ctypes.Union):
    _fields_ = [("client", ClientMessage), ("pad", ctypes.c_long * 24)]


display = x11.XOpenDisplay(os.environ.get("DISPLAY", "").encode() or None)
if not display:
    print("cannot open the display", file=sys.stderr)
    sys.exit(2)
protocols = x11.XInternAtom(display, b"WM_PROTOCOLS", 0)
delete = x11.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
event = Event()
event.client.type = 33  # ClientMessage
event.client.display = display
event.client.window = window
event.client.message_type = protocols
event.client.format = 32
event.client.data[0] = delete
event.client.data[1] = 0  # CurrentTime
x11.XSendEvent(display, window, 0, 0, ctypes.byref(event))
x11.XFlush(display)
x11.XCloseDisplay(display)
