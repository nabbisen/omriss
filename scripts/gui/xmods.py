"""Modifier keys for the private X server, set through XKB (RFC-081 §12.5).

Since Xwayland 26.1.0 a Control press injected through XTEST (what `xdotool key ctrl+p` does) no
longer changes the server's modifier state, so the key arrives without it. XKB can set the state the
keyboard would hold while the key is down, and that arrives as a real modifier. So the harness locks
the modifiers around a chord and unlocks them after.

    xmods.py mask CHORD      print the modifier mask of an xdotool chord ("ctrl+shift+p" -> 5), with the
                             Shift or AltGr the key's own symbol needs on this keyboard ("A" -> 1)
    xmods.py lock MASK       lock those modifiers
    xmods.py unlock MASK     release them
    xmods.py state           print the server's modifier state: effective, base, latched and locked masks, and the group
                             (what a failed chord's evidence says, RFC-090 section 24.2)

Needs DISPLAY. Standard library only (libX11 through ctypes).
"""
import ctypes
import ctypes.util
import sys

# X's modifier masks, and the names xdotool takes for them.
MASKS = {"shift": 0x01, "ctrl": 0x04, "control": 0x04, "alt": 0x08, "meta": 0x08, "super": 0x40}
XKB_USE_CORE_KBD = 0x100


def mask_of(chord: str) -> int:
    """The modifiers in `chord`: every part but the last is one. The last is the key itself, and what
    its symbol needs on this keyboard (Shift for `A` or `question`, AltGr for some) is one too: xdotool
    would press them by injection, which Xwayland 26.1.0 ignores."""
    mask = 0
    parts = chord.split("+")
    for part in parts[:-1]:
        name = part.lower()
        if name not in MASKS:
            raise SystemExit(f"xmods: not a modifier: {part!r} in {chord!r}")
        mask |= MASKS[name]
    return mask | needed_by(parts[-1])


def _x11():
    x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XStringToKeysym.restype = ctypes.c_ulong
    x11.XStringToKeysym.argtypes = [ctypes.c_char_p]
    x11.XDisplayKeycodes.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_int), ctypes.POINTER(ctypes.c_int)]
    x11.XkbKeycodeToKeysym.restype = ctypes.c_ulong
    x11.XkbKeycodeToKeysym.argtypes = [ctypes.c_void_p, ctypes.c_ubyte, ctypes.c_int, ctypes.c_int]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    return x11


def needed_by(key: str) -> int:
    """What the plain keyboard needs held for `key`'s symbol: 0 when a key prints it on its own (the
    lowest level on any key), Shift for the second level, AltGr (Mod5) for the third and fourth. Also
    0 when the symbol is unknown or the display cannot be asked: the key goes as it was."""
    x11 = _x11()
    sym = x11.XStringToKeysym(key.encode())
    display = x11.XOpenDisplay(None)
    if not sym or not display:
        return 0
    try:
        lo, hi = ctypes.c_int(), ctypes.c_int()
        x11.XDisplayKeycodes(display, ctypes.byref(lo), ctypes.byref(hi))
        best = None
        for level in range(4):
            for code in range(lo.value, hi.value + 1):
                if x11.XkbKeycodeToKeysym(display, code, 0, level) == sym:
                    best = level
                    break
            if best is not None:
                break
        if best is None:
            return 0
        return (MASKS["shift"] if best in (1, 3) else 0) | (0x80 if best >= 2 else 0)
    finally:
        x11.XCloseDisplay(display)


def lock(mask: int, on: bool) -> None:
    x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XkbLockModifiers.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_uint, ctypes.c_uint]
    x11.XkbLockModifiers.restype = ctypes.c_int
    x11.XFlush.argtypes = [ctypes.c_void_p]
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    display = x11.XOpenDisplay(None)
    if not display:
        raise SystemExit("xmods: cannot open the display")
    if not x11.XkbLockModifiers(display, XKB_USE_CORE_KBD, mask, mask if on else 0):
        raise SystemExit("xmods: the server refused the modifier change")
    x11.XFlush(display)
    x11.XCloseDisplay(display)


class _XkbState(ctypes.Structure):
    _fields_ = [("group", ctypes.c_ubyte), ("locked_group", ctypes.c_ubyte), ("base_group", ctypes.c_ushort),
                ("latched_group", ctypes.c_ushort), ("mods", ctypes.c_ubyte), ("base_mods", ctypes.c_ubyte),
                ("latched_mods", ctypes.c_ubyte), ("locked_mods", ctypes.c_ubyte), ("compat_state", ctypes.c_ubyte),
                ("grab_mods", ctypes.c_ubyte), ("compat_grab_mods", ctypes.c_ubyte), ("lookup_mods", ctypes.c_ubyte),
                ("compat_lookup_mods", ctypes.c_ubyte), ("ptr_buttons", ctypes.c_ushort)]


def state() -> str:
    x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XkbGetState.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.POINTER(_XkbState)]
    x11.XkbGetState.restype = ctypes.c_int
    x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
    display = x11.XOpenDisplay(None)
    if not display:
        return "XKB state: the display cannot be opened"
    s = _XkbState()
    ok = x11.XkbGetState(display, XKB_USE_CORE_KBD, ctypes.byref(s))
    x11.XCloseDisplay(display)
    if ok != 0:
        return "XKB state: the server did not answer"
    return (f"XKB modifiers: effective={s.mods:#04x} base={s.base_mods:#04x} latched={s.latched_mods:#04x} "
            f"locked={s.locked_mods:#04x} group={s.group}")


def main(argv: list) -> int:
    if len(argv) == 2 and argv[1] == "state":
        print(state())
        return 0
    if len(argv) != 3 or argv[1] not in ("mask", "lock", "unlock"):
        print(__doc__, file=sys.stderr)
        return 2
    if argv[1] == "mask":
        print(mask_of(argv[2]))
    else:
        lock(int(argv[2]), argv[1] == "lock")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
