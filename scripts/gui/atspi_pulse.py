"""Ask a running application the same cheap question over and over, and say when it answered late: whether its thread is free.

    python3 -I atspi_pulse.py omriss SECONDS [--out FILE]

The question is the application's own accessible name (one call to the application's accessibility bus, which the
application answers from its main thread: an accessibility query is answered only when the window's thread is free,
`regress-late-typing.sh`'s `save`). Each answer is stamped with the time it came, in milliseconds on the monotonic clock
(`time.monotonic_ns() // 10**6`, the clock `xframes.py` uses), one `t_ms answered` line each. At the end a summary:

    answers N, longest gap G ms, gaps of 100 ms or more: [(start_ms, length_ms), ...]

A gap is the time between two answers: while the application is held, the call waits, and the gap is as long as the
hold. Read-only. A QA tool, not shipped code.
"""
import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402


def main(argv):
    out = None
    pos = []
    i = 0
    while i < len(argv):
        if argv[i] == "--out":
            out = argv[i + 1]
            i += 2
        else:
            pos.append(argv[i])
            i += 1
    if len(pos) != 2:
        print("usage: atspi_pulse.py APP SECONDS [--out FILE]", file=sys.stderr)
        return 64
    app_name, seconds = pos[0], float(pos[1])
    Atspi.init()
    desktop = Atspi.get_desktop(0)
    app = None
    deadline = time.time() + 10
    while app is None and time.time() < deadline:
        for n in range(desktop.get_child_count()):
            a = desktop.get_child_at_index(n)
            if a is not None and app_name.lower() in (a.get_name() or "").lower():
                app = a
                break
        if app is None:
            time.sleep(0.25)
    if app is None:
        print(f"NOT ON THE ACCESSIBILITY BUS: {app_name!r}", file=sys.stderr)
        return 2
    print("start_ms", time.monotonic_ns() // 10**6)
    stamps = []
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        try:
            # The first child (the window) and its name: a call into the application, not a cached answer.
            window = app.get_child_at_index(0)
            if window is not None:
                window.get_name()
                window.get_state_set()
        except Exception:  # noqa: BLE001
            pass
        stamps.append(time.monotonic_ns() // 10**6)
        time.sleep(0.01)
    if out:
        with open(out, "w") as f:
            for t in stamps:
                f.write(f"{t} answered\n")
    gaps = [(a, b - a) for a, b in zip(stamps, stamps[1:])]
    longest = max((g for _, g in gaps), default=0)
    long_gaps = [(a, g) for a, g in gaps if g >= 100]
    print(f"answers {len(stamps)}, longest gap {longest} ms")
    print("gaps of 100 ms or more (start_ms, length_ms):", long_gaps)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
