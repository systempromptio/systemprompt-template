#!/usr/bin/env python3
"""The walk's contact sheet: every capture under DIR as labelled thumbnails
in one PNG, one band per segment in run order, headed by the segment's name
and its result line from events.txt; a segment with more frames than a line
holds wraps inside its own band."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(sys.argv[1])
out = Path(sys.argv[2]) if len(sys.argv) > 2 else root / "sheet.png"
cols, width, pad, label, head = 8, 300, 10, 18, 28
background, band, ink, faint = (32, 32, 36), (44, 44, 50), (220, 220, 225), (150, 150, 160)


def outcome(segment):
    events = segment / "events.txt"
    if not events.exists():
        return ""
    lines = [l.strip() for l in events.read_text(encoding="utf-8-sig", errors="replace").splitlines() if l.strip()]
    return lines[-1].split(" ", 1)[-1] if lines else ""


segments = []
for segment in sorted(p for p in root.iterdir() if p.is_dir()):
    frames = sorted(segment.glob("*.png"))
    if not frames:
        continue
    cells = []
    for path in frames:
        image = Image.open(path).convert("RGB")
        height = round(image.height * width / image.width)
        cells.append((path.stem, image.resize((width, height), Image.LANCZOS)))
    lines = [cells[i:i + cols] for i in range(0, len(cells), cols)]
    heights = [max(c[1].height for c in line) + label for line in lines]
    segments.append((segment.name, outcome(segment), lines, heights))
if not segments:
    sys.exit(f"sheet.py: no captures under {root}")

sheet_width = pad + cols * (width + pad)
total = pad + sum(head + sum(h + pad for h in heights) + pad for _, _, _, heights in segments)
sheet = Image.new("RGB", (sheet_width, total), background)
draw = ImageDraw.Draw(sheet)
y = pad
count = 0
for name, result, lines, heights in segments:
    tall = head + sum(h + pad for h in heights)
    draw.rectangle([pad // 2, y - pad // 2, sheet_width - pad // 2, y + tall], fill=band)
    draw.text((pad, y + 6), name, fill=ink)
    draw.text((pad + 220, y + 6), result, fill=faint)
    y += head
    for line, h in zip(lines, heights):
        for i, (stem, image) in enumerate(line):
            x = pad + i * (width + pad)
            draw.text((x, y + 3), stem, fill=ink)
            sheet.paste(image, (x, y + label))
            count += 1
        y += h + pad
    y += pad
sheet.save(out)
print(f"sheet.py: {count} frames in {len(segments)} segments -> {out}")
