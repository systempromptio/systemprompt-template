#!/usr/bin/env python3
"""The walk's contact sheet: every capture under DIR (segment folders in
order, frames in name order) as labelled thumbnails in one PNG."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(sys.argv[1])
out = Path(sys.argv[2]) if len(sys.argv) > 2 else root / "sheet.png"
cols, width, pad, label = 4, 560, 12, 22
frames = sorted(p for p in root.glob("*/*.png"))
if not frames:
    sys.exit(f"sheet.py: no captures under {root}")
cells = []
for path in frames:
    image = Image.open(path).convert("RGB")
    height = round(image.height * width / image.width)
    cells.append((f"{path.parent.name}/{path.stem}", image.resize((width, height), Image.LANCZOS)))
rows = [cells[i:i + cols] for i in range(0, len(cells), cols)]
heights = [max(c[1].height for c in row) + label for row in rows]
sheet = Image.new("RGB", (pad + cols * (width + pad), pad + sum(h + pad for h in heights)), (32, 32, 36))
draw = ImageDraw.Draw(sheet)
y = pad
for row, h in zip(rows, heights):
    for i, (name, image) in enumerate(row):
        x = pad + i * (width + pad)
        draw.text((x, y + 4), name, fill=(220, 220, 225))
        sheet.paste(image, (x, y + label))
    y += h + pad
sheet.save(out)
print(f"sheet.py: {len(frames)} frames -> {out}")
