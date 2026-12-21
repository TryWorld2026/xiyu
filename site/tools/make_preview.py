"""Build review sheets from the screenshots captured by verify_faithful.py.

This script only arranges existing browser captures. It does not fabricate
application screenshots or alter the cited evidence images.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
SHOTS = ROOT / "verification" / "screens"


def font(size):
    for path in ("C:/Windows/Fonts/msyh.ttc", "C:/Windows/Fonts/segoeui.ttf"):
        try:
            return ImageFont.truetype(path, size)
        except OSError:
            pass
    return ImageFont.load_default()


def board(names, tile, cols, out):
    w, h = tile
    caption = 34
    rows = (len(names) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * w, rows * (h + caption)), "#111111")
    draw = ImageDraw.Draw(sheet)
    for i, name in enumerate(names):
        x, y = (i % cols) * w, (i // cols) * (h + caption)
        with Image.open(SHOTS / name) as original:
            im = original.convert("RGB").resize((w, h), Image.Resampling.LANCZOS)
            sheet.paste(im, (x, y))
        draw.text((x + 8, y + h + 4), name[:-4], fill="#efdccd", font=font(16))
    sheet.save(ROOT / "verification" / out, quality=90, optimize=True)


if __name__ == "__main__":
    board(["01-desktop-hero.png", "02-desktop-awards.png", "03-desktop-value.png",
           "04-desktop-notes.png", "05-desktop-gallery.png", "06-desktop-principles.png"],
          (480, 334), 3, "overview-desktop-1.jpg")
    board(["07-desktop-moment-rest.png", "07-desktop-moment-focus.png", "07-desktop-moment-music.png",
           "07-desktop-moment-agent.png", "08-desktop-benefits.png", "09-desktop-download.png",
           "10-desktop-release-dialog.png", "11-desktop-footer.png"],
          (480, 334), 3, "overview-desktop-2.jpg")
    board(["12-mobile-hero.png", "13-mobile-moment-rest.png", "13-mobile-moment-focus.png",
           "13-mobile-moment-music.png", "13-mobile-moment-agent.png", "14-mobile-notes.png"],
          (260, 563), 3, "overview-mobile-1.jpg")
    board(["15-mobile-benefits.png", "16-mobile-download.png", "17-mobile-release-top.png",
           "18-mobile-release-bottom.png", "19-mobile-footer.png"],
          (260, 563), 3, "overview-mobile-2.jpg")
    print("Wrote four overview sheets to verification/.")
