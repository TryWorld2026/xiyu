"""Build 汐屿's checked-in PNG/ICO from the original master artwork.

Requires Pillow and numpy. The generated master lives outside the source tree
until it is copied to assets/brand/xiyu-icon-master.png.
"""
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
MASTER = ROOT / "assets" / "brand" / "xiyu-icon-master.png"
PNG = ROOT / "assets" / "xiyu-icon.png"
ICO = ROOT / "assets" / "xiyu.ico"
SIZES = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]


def main() -> None:
    rgb = np.asarray(Image.open(MASTER).convert("RGB"))
    # The image model paints the area outside the squircle pure black. Keep
    # every painted pixel and turn only that exterior transparent.
    painted = rgb.max(axis=2) > 3
    ys, xs = np.where(painted)
    top, bottom, left, right = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    side = max(bottom - top, right - left)
    square = np.zeros((side, side, 4), dtype=np.uint8)
    y0 = (side - (bottom - top)) // 2
    x0 = (side - (right - left)) // 2
    square[y0:y0 + bottom - top, x0:x0 + right - left, :3] = rgb[top:bottom, left:right]
    square[y0:y0 + bottom - top, x0:x0 + right - left, 3] = painted[top:bottom, left:right] * 255
    # Premultiplied resampling avoids a dark fringe at the squircle boundary.
    art = Image.fromarray(square).resize((1024, 1024), Image.Resampling.LANCZOS)
    art.save(PNG, optimize=True)
    icon_base = art.resize((256, 256), Image.Resampling.LANCZOS)
    icon_base.save(ICO, format="ICO", sizes=SIZES)
    print(f"{PNG.name}: {PNG.stat().st_size} bytes; {ICO.name}: {ICO.stat().st_size} bytes")


if __name__ == "__main__":
    main()
