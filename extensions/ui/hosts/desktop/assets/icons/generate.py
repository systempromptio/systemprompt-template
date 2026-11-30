#!/usr/bin/env python3
"""Writes the app icon files of the desktop host from the site's icon.

    python3 extensions/ui/hosts/desktop/assets/icons/generate.py

Source: storage/files/images/icon-256.png, the 256 px raster of
storage/files/images/icon.svg. Needs Pillow. Output, beside this script:

    icon.ico   16, 24, 32, 48, 64, 128 and 256 px, BMP-encoded so every
               resource compiler reads it; build.rs embeds it as icon resource
               1 and package.ps1 stages it for the installer
    icon.icns  16, 32, 64, 128 and 256 px as PNG elements; bundle.sh copies it
               into the macOS bundle
    icon.png   256 px; the host embeds it as the window, taskbar and tray icon

Nothing is scaled up: the largest image in every file is the 256 px source.
Pillow's own ICNS writer always adds 512 and 1024 px elements by enlarging the
source, so the container is written here instead; a sharp 512 or 1024 px
element needs a render of icon.svg at that size.
"""

import io
import struct
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[5] / "storage/files/images/icon-256.png"
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
MASTER = 256
# ICNS element type and its pixel size; ic11 to ic13 are the 2x variants.
ICNS_ELEMENTS = (
    (b"icp4", 16),
    (b"icp5", 32),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic07", 128),
    (b"ic13", 256),
    (b"ic08", 256),
)


def png_bytes(image):
    out = io.BytesIO()
    image.save(out, format="PNG", optimize=True)
    return out.getvalue()


def icns(master):
    scaled = {}
    for _, size in ICNS_ELEMENTS:
        if size not in scaled:
            scaled[size] = png_bytes(master.resize((size, size), Image.Resampling.LANCZOS))
    elements = [(kind, scaled[size]) for kind, size in ICNS_ELEMENTS]
    toc = b"".join(kind + struct.pack(">I", 8 + len(data)) for kind, data in elements)
    body = b"TOC " + struct.pack(">I", 8 + len(toc)) + toc
    body += b"".join(kind + struct.pack(">I", 8 + len(data)) + data for kind, data in elements)
    return b"icns" + struct.pack(">I", 8 + len(body)) + body


def main():
    master = Image.open(SOURCE).convert("RGBA")
    if master.size != (MASTER, MASTER):
        raise SystemExit(f"{SOURCE} is {master.size}, expected {MASTER} px square")
    master.save(HERE / "icon.png", format="PNG", optimize=True)
    master.save(
        HERE / "icon.ico",
        format="ICO",
        sizes=[(size, size) for size in ICO_SIZES],
        bitmap_format="bmp",
    )
    (HERE / "icon.icns").write_bytes(icns(master))
    for name in ("icon.png", "icon.ico", "icon.icns"):
        print(f"{name}  {(HERE / name).stat().st_size} bytes")


if __name__ == "__main__":
    main()
