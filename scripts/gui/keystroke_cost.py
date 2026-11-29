#!/usr/bin/env python3
"""Seconds from one keystroke to idle, for RFC-068 §14's editing limit.

    keystroke_cost.py APP_PID X11_WINDOW DISPLAY [KEYS]

Sends KEYS single keystrokes (`xdotool key x`, one every 4 s) to the window and, after each, samples
the CPU time of the application and every process under it (the WebKit processes) every 5 ms. The
keystroke is *done* when the first burst of work (20 ms windows in which those processes used at
least 20% of one core between them) is followed by 100 ms of quiet; later bursts (the caret's blink)
are not the keystroke. That is "from input to idle": the page, the application's own
work and the repaint all count, and nothing waits for a fixed time. The resolution is the kernel's
clock tick (10 ms). Prints one line per keystroke, then the median.

Not shipped code: a measuring tool, like procsample.py of Task 030.
"""
import os, statistics, subprocess, sys, time

app_pid, window, display = int(sys.argv[1]), sys.argv[2], sys.argv[3]
keys = int(sys.argv[4]) if len(sys.argv) > 4 else 5
TICK = os.sysconf("SC_CLK_TCK")


def descendants(root):
    kids, out = {}, {root}
    for entry in os.listdir("/proc"):
        if entry.isdigit():
            try:
                with open(f"/proc/{entry}/stat") as f:
                    rest = f.read().rsplit(")", 1)[1].split()
                kids.setdefault(int(rest[1]), []).append(int(entry))
            except OSError:
                pass
    todo = [root]
    while todo:
        for k in kids.get(todo.pop(), []):
            out.add(k)
            todo.append(k)
    return out


def cpu_ticks(pids):
    total = 0
    for pid in pids:
        try:
            with open(f"/proc/{pid}/stat") as f:
                rest = f.read().rsplit(")", 1)[1].split()
            total += int(rest[11]) + int(rest[12])  # utime + stime
        except OSError:
            pass
    return total


def sample(seconds, pids):
    """[(t, cumulative ticks)] every 5 ms for `seconds`."""
    out, end = [], time.monotonic() + seconds
    while time.monotonic() < end:
        out.append((time.monotonic(), cpu_ticks(pids)))
        time.sleep(0.005)
    return out


results = []
for i in range(keys):
    pids = descendants(app_pid)
    time.sleep(1.0)  # settle from the previous keystroke
    t0 = time.monotonic()
    subprocess.run(["xdotool", "key", "--window", window, "x"], env={**os.environ, "DISPLAY": display}, check=True)
    samples = sample(3.0, pids)
    # A window is busy when the processes used >= 20% of a core over 20 ms. The keystroke's work is
    # the first run of busy windows, ended by the first quiet stretch of 100 ms (the caret's blink
    # and the page's own timers make later, separate bursts that are not the keystroke).
    last, quiet_since, started = t0, None, False
    for j in range(len(samples)):
        k = j
        while k < len(samples) and samples[k][0] - samples[j][0] < 0.020:
            k += 1
        if k >= len(samples):
            break
        span = samples[k][0] - samples[j][0]
        busy = (samples[k][1] - samples[j][1]) / TICK / span >= 0.20
        if busy:
            started, quiet_since, last = True, None, samples[k][0]
        elif started:
            quiet_since = quiet_since if quiet_since is not None else samples[j][0]
            if samples[k][0] - quiet_since >= 0.100:
                break
    took = last - t0
    results.append(took)
    print(f"  keystroke {i + 1}: {took * 1000:.0f} ms", flush=True)
print(f"  median {statistics.median(results) * 1000:.0f} ms, max {max(results) * 1000:.0f} ms", flush=True)
