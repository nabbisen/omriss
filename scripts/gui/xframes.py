"""Watch a small square of a window on the X display, and say when what it shows changes: what the user sees of an
application that repaints it on every frame (`build-late-typing.sh --ticker`), and where it stopped drawing.

    DISPLAY=:2 python3 -I xframes.py WINDOW_ID SECONDS [--box X Y W H] [--out FILE]

Reads the window's own pixels with XGetImage (libX11, through ctypes: no other package), about every 2 ms, from the
ticker's square (the window's top left 16 by 16 pixels, or --box). A change in what it holds is a frame the user could
see; the lines written (`t_ms changed`) are the times of those changes, in milliseconds on the monotonic clock, one per
line. At the end, a summary on stdout:

    frames N, per second F, longest gap G ms, gaps of 100 ms or more: [(start_ms, length_ms), ...]

Times are `time.monotonic_ns() // 10**6`, the same clock `atspi_pulse.py` and `measure-save-frames.sh` use, so the three
can be put on one axis. The start is printed first (`start_ms`).

Read-only. A QA tool, not shipped code.
"""
import ctypes
import ctypes.util
import sys
import time


def main(argv):
    box = (0, 0, 16, 16)
    out = None
    pos = []
    i = 0
    while i < len(argv):
        if argv[i] == "--box":
            box = tuple(int(v) for v in argv[i + 1 : i + 5])
            i += 5
        elif argv[i] == "--out":
            out = argv[i + 1]
            i += 2
        else:
            pos.append(argv[i])
            i += 1
    if len(pos) != 2:
        print(__doc__.strip().splitlines()[0], file=sys.stderr)
        print("usage: xframes.py WINDOW_ID SECONDS [--box X Y W H] [--out FILE]", file=sys.stderr)
        return 64
    window, seconds = int(pos[0], 0), float(pos[1])

    x11 = ctypes.CDLL(ctypes.util.find_library("X11") or "libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XOpenDisplay.argtypes = [ctypes.c_char_p]
    x11.XGetImage.restype = ctypes.c_void_p
    x11.XGetImage.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_int, ctypes.c_uint, ctypes.c_uint,
                              ctypes.c_ulong, ctypes.c_int]
    x11.XGetPixel.restype = ctypes.c_ulong
    x11.XGetPixel.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int]
    x11.XDestroyImage.argtypes = [ctypes.c_void_p]
    display = x11.XOpenDisplay(None)
    if not display:
        print("xframes: cannot open the display (DISPLAY is not set?)", file=sys.stderr)
        return 2
    ALL_PLANES = 0xFFFFFFFFFFFFFFFF
    ZPIXMAP = 2
    x, y, w, h = box
    # A few pixels of the square are enough: its colour changes as a whole.
    points = [(w // 4, h // 4), (3 * w // 4, h // 4), (w // 2, h // 2), (w // 4, 3 * h // 4), (3 * w // 4, 3 * h // 4)]

    def look():
        image = x11.XGetImage(display, window, x, y, w, h, ALL_PLANES, ZPIXMAP)
        if not image:
            return None
        try:
            return tuple(x11.XGetPixel(image, px, py) for px, py in points)
        finally:
            x11.XDestroyImage(image)

    t0 = time.monotonic()
    print("start_ms", time.monotonic_ns() // 10**6)
    changes = []
    last = look()
    if last is None:
        print("xframes: the window has no pixels to read (is it mapped, and the box inside it?)", file=sys.stderr)
        return 1
    end = t0 + seconds
    reads = 0
    while True:
        now = time.monotonic()
        if now >= end:
            break
        seen = look()
        reads += 1
        if seen is not None and seen != last:
            changes.append(time.monotonic_ns() // 10**6)
            last = seen
        time.sleep(0.002)
    if out:
        with open(out, "w") as f:
            for t in changes:
                f.write(f"{t} changed\n")
    gaps = [(a, b - a) for a, b in zip(changes, changes[1:])]
    longest = max((g for _, g in gaps), default=0)
    long_gaps = [(a, g) for a, g in gaps if g >= 100]
    print(f"reads {reads}, frames {len(changes)}, per second {len(changes) / seconds:.1f}, longest gap {longest} ms")
    print("gaps of 100 ms or more (start_ms, length_ms):", long_gaps)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
