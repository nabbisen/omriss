#!/usr/bin/env python3
"""Seconds from a key to idle, for an action that makes omriss write a field (RFC-090 §8.2.6).

    action_cost.py APP_PID X11_WINDOW DISPLAY LABEL=KEY [LABEL=KEY ...]

Sends each KEY in turn (an `xdotool key` name), and samples the CPU time of the application and
every process under it (the WebView's) every 5 ms. The action is *done* at the last 20 ms window in
which those processes used at least 20% of one core before 1 s in which they did not: unlike
`keystroke_cost.py`'s first burst, this does not stop at a pause between the application's work
and the page's. Prints one `LABEL milliseconds` line for each. Not shipped code.
"""
import os, subprocess, sys, time

app_pid, window, display = int(sys.argv[1]), sys.argv[2], sys.argv[3]
TICK = os.sysconf("SC_CLK_TCK")
QUIET, LIMIT = 1.0, 120.0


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
            total += int(rest[11]) + int(rest[12])
        except OSError:
            pass
    return total


def idle_after(pids, t0):
    """The time of the last busy window before QUIET seconds without one."""
    samples, last, j = [(time.monotonic(), cpu_ticks(pids))], None, 0
    while True:
        time.sleep(0.005)
        samples.append((time.monotonic(), cpu_ticks(pids)))
        now, ticks = samples[-1]
        while now - samples[j + 1][0] >= 0.020:
            j += 1
        span = now - samples[j][0]
        if span >= 0.020 and (ticks - samples[j][1]) / TICK / span >= 0.20:
            last = now
        if (last is not None and now - last >= QUIET) or now - t0 >= LIMIT:
            return last or now
        if last is None and now - t0 >= 5.0:
            return t0


for spec in sys.argv[4:]:
    label, key = spec.split("=", 1)
    pids = descendants(app_pid)
    time.sleep(1.0)
    t0 = time.monotonic()
    subprocess.run(["xdotool", "key", "--window", window, key], env={**os.environ, "DISPLAY": display}, check=True)
    print(f"{label} {(idle_after(pids, t0) - t0) * 1000:.0f}", flush=True)
