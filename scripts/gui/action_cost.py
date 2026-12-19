#!/usr/bin/env python3
"""What an action that makes omriss write a field costs, from its key (RFC-090 §8.2.6).

    action_cost.py APP_PID X11_WINDOW DISPLAY LABEL=KEY [LABEL=KEY ...]

Sends each KEY in turn (an `xdotool key` name) and, for 12 s after it, samples the CPU time of the
application and every process under it (the WebView's) every 5 ms. A 20 ms window in which they
used at least 20% of one core is busy; busy windows less than 100 ms apart make one stretch.
Prints one line for each KEY:

    LABEL first F ms, settled S ms, cpu C s

first    the end of the first stretch.
settled  the end of the last stretch of at least 100 ms, or `first` if that is later.
cpu      CPU seconds over the 12 s.

"Idle" cannot be waited for: with a large text on screen the processes do 36–60 ms of work about
every 0.6 s for as long as it is there, so they are never quiet. Stretches that short do not count
towards `settled`. Not shipped code.
"""
import os, subprocess, sys, time

# The modifiers of a chord are set through XKB, as every other key of the harness (`gui__xkey`, RFC-081 §12.5): on
# Xwayland 26 a Control press injected by XTEST changes nothing, so `ctrl+z` arrived as a "z" typed into the field,
# and the numbers below were the cost of typing a letter, with no error. `-I` leaves the script's own folder off the
# path, so it is put on it here.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.dont_write_bytecode = True
import xmods

app_pid, window, display = int(sys.argv[1]), sys.argv[2], sys.argv[3]
TICK = os.sysconf("SC_CLK_TCK")
WINDOW, GAP, LONG = 12.0, 0.100, 0.100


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


def busy_stretches(pids, t0):
    """The busy stretches in the WINDOW seconds after `t0`, as [start, end] seconds from it."""
    samples, j, stretches = [(time.monotonic(), cpu_ticks(pids))], 0, []
    while samples[-1][0] - t0 < WINDOW:
        time.sleep(0.005)
        samples.append((time.monotonic(), cpu_ticks(pids)))
        now, ticks = samples[-1]
        while now - samples[j + 1][0] >= 0.020:
            j += 1
        span = now - samples[j][0]
        if span >= 0.020 and (ticks - samples[j][1]) / TICK / span >= 0.20:
            start = samples[j][0] - t0
            if stretches and start - stretches[-1][1] < GAP:
                stretches[-1][1] = now - t0
            else:
                stretches.append([start, now - t0])
    return stretches


for spec in sys.argv[4:]:
    label, key = spec.split("=", 1)
    pids = descendants(app_pid)
    time.sleep(1.0)
    before = cpu_ticks(pids)
    t0 = time.monotonic()
    env = {**os.environ, "DISPLAY": display}
    os.environ["DISPLAY"] = display
    mask = xmods.mask_of(key)
    if mask:
        xmods.lock(mask, True)
        time.sleep(0.1)
    try:
        subprocess.run(["xdotool", "key", "--window", window, key], env=env, check=True)
    finally:
        # A failed key never leaves a modifier locked.
        if mask:
            time.sleep(0.1)
            xmods.lock(mask, False)
    stretches = busy_stretches(pids, t0)
    cpu = (cpu_ticks(pids) - before) / TICK
    first = stretches[0][1] if stretches else 0.0
    settled = max([first] + [end for start, end in stretches if end - start >= LONG])
    print(f"{label} first {first * 1000:.0f} ms, settled {settled * 1000:.0f} ms, cpu {cpu:.2f} s", flush=True)
