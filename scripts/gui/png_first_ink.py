#!/usr/bin/env python3
"""png_first_ink.py FILE X Y WIDTH HEIGHT: the first thing drawn in a button, as `WIDTH HEIGHT GAP`.

The part is the box of a button (from `atspi_extents.py ... box`). A pixel is ink when it is far from the part's
most common color; ink columns closer than 3 px belong to one thing (the letters of a word are 1 px apart, a picture
is 5 px or more from its word). WIDTH and HEIGHT are the first thing's, from the left edge (the start side); GAP is
the space between it and what follows (0 when nothing does). A picture before a word is a first thing about as wide
as it is high, with a gap after it; a word with no picture is a first thing as wide as the word. Exit status 1 when
nothing is drawn. A QA tool, not shipped code.
"""
import sys

from PIL import Image

path, x, y, w, h = sys.argv[1], *(int(a) for a in sys.argv[2:6])
image = Image.open(path).convert("L")
box = image.crop((x + 3, y + 3, x + w - 3, y + h - 3))
pixels = box.load()
count, background = max(box.getcolors(box.width * box.height))
columns = [
    [j for j in range(box.height) if abs(pixels[i, j] - background) > 60] for i in range(box.width)
]
runs, start, last = [], None, None
for i, rows in enumerate(columns):
    if not rows:
        continue
    if start is None:
        start = last = i
    elif i - last > 3:
        runs.append((start, last))
        start = i
    last = i
if start is not None:
    runs.append((start, last))
if not runs:
    sys.exit(1)
first = runs[0]
rows = [j for i in range(first[0], first[1] + 1) for j in columns[i]]
gap = runs[1][0] - first[1] - 1 if len(runs) > 1 else 0
print(first[1] - first[0] + 1, max(rows) - min(rows) + 1, gap)
