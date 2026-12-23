#!/usr/bin/env python3
"""Build the app icons from the SVG sources in assets/icon/.

Writes:
  assets/app.ico                      Windows icon (16-256 px), embedded by build.rs
  macos/resources/AppIcon.icns        macOS icon (16-1024 px), copied by build-app.sh
  assets/icon/app-icon-1024.png       preview / README image

Sizes of 32 px and below use the "-small" SVGs, which drop fine detail so the
icon stays crisp in the taskbar, title bar, Finder lists and the tray.

Run from the repo root:
  python3 -m pip install resvg-py pillow
  python3 tools/make_icon.py
"""
import io
import struct
from pathlib import Path

import resvg_py
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "assets" / "icon"
SMALL_MAX = 32


def render(svg: Path, px: int) -> Image.Image:
    png = resvg_py.svg_to_bytes(svg_path=str(svg), width=px, height=px)
    return Image.open(io.BytesIO(bytes(png))).convert("RGBA")


def frames(platform: str, sizes):
    full, small = SRC / f"app-icon-{platform}.svg", SRC / f"app-icon-{platform}-small.svg"
    return [render(small if s <= SMALL_MAX else full, s) for s in sizes]


# ICNS entry types holding PNG data, by pixel size (1x and Retina @2x slots).
ICNS_TYPES = [
    (b"icp4", 16), (b"icp5", 32), (b"ic11", 32), (b"icp6", 64), (b"ic12", 64),
    (b"ic07", 128), (b"ic08", 256), (b"ic13", 256), (b"ic09", 512), (b"ic14", 512),
    (b"ic10", 1024),
]


def write_icns(path: Path, images: dict):
    chunks = b""
    for kind, px in ICNS_TYPES:
        buf = io.BytesIO()
        images[px].save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        chunks += kind + struct.pack(">I", len(data) + 8) + data
    path.write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)


def main():
    ico_sizes = [256, 128, 96, 64, 48, 40, 32, 24, 20, 16]
    ico = frames("windows", ico_sizes)
    ico_path = ROOT / "assets" / "app.ico"
    ico[0].save(ico_path, format="ICO", sizes=[(s, s) for s in ico_sizes], append_images=ico[1:])
    print(f"wrote {ico_path.relative_to(ROOT)}")

    icns_sizes = [1024, 512, 256, 128, 64, 32, 16]
    icns = frames("macos", icns_sizes)
    icns_path = ROOT / "macos" / "resources" / "AppIcon.icns"
    write_icns(icns_path, dict(zip(icns_sizes, icns)))
    print(f"wrote {icns_path.relative_to(ROOT)}")

    preview = SRC / "app-icon-1024.png"
    icns[0].save(preview)
    print(f"wrote {preview.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
