#!/usr/bin/env python3
"""png_text_rows.py FILE X Y WIDTH HEIGHT: how the text in a part of a screenshot is set, as `PITCH WIDTH`.

The part is the box of an editor (from `atspi_extents.py ... box`). A pixel is ink when it is far from the
part's most common color. PITCH is the median distance, in pixels, between the tops of the rows of text: the
line spacing as it is drawn. WIDTH is the narrowest of the rows' widths (leftmost to rightmost ink): the font as
it is drawn, because the same words are wider in one face than in another. Exit status 1 when there are fewer
than three rows. A QA tool, not shipped code.
"""
import statistics
import sys

from PIL import Image

path, x, y, w, h = sys.argv[1], *(int(a) for a in sys.argv[2:6])
image = Image.open(path).convert("L")
# Inside the editor's border and scrollbar.
box = image.crop((x + 6, y + 4, x + w - 18, y + h - 4))
pixels = box.load()
count, background = max(box.getcolors(box.width * box.height))
rows = []
for j in range(box.height):
    ink = [i for i in range(box.width) if abs(pixels[i, j] - background) > 60]
    rows.append((min(ink), max(ink)) if ink else None)
runs = []
start = None
for j, row in enumerate(rows + [None]):
    if row is not None and start is None:
        start = j
    elif row is None and start is not None:
        lo = min(r[0] for r in rows[start:j])
        hi = max(r[1] for r in rows[start:j])
        runs.append((start, hi - lo))
        start = None
# A row of text is a run of ink rows; the first and the last may be cut by the edge of the editor, and a run
# made only of the caret is not wide.
runs = [r for r in runs if r[1] > 30 and r[0] > 0]
if len(runs) < 3:
    sys.exit(1)
pitches = [b[0] - a[0] for a, b in zip(runs, runs[1:])]
print("%.1f %d" % (statistics.median(pitches), min(r[1] for r in runs)))
