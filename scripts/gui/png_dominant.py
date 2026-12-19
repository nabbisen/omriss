#!/usr/bin/env python3
"""png_dominant.py FILE: the color that most pixels of a screenshot have, as #rrggbb."""
import sys
from PIL import Image

image = Image.open(sys.argv[1]).convert("RGB")
count, (r, g, b) = max(image.getcolors(image.width * image.height))
print("#%02x%02x%02x" % (r, g, b))
