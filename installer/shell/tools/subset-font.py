"""Build the tiny display face embedded by the installer shell.

Input: Smiley Sans Oblique 2.0.1 (OFL-1.1), supplied with the public web build.
Output: installer/shell/assets/xiyu-display.ttf, containing only visible UI glyphs.
"""
from pathlib import Path
import sys

from fontTools import subset
from fontTools.ttLib import TTFont

here = Path(__file__).resolve().parent
source = Path(sys.argv[1])
out = here.parent / "assets" / "xiyu-display.ttf"
out.parent.mkdir(parents=True, exist_ok=True)
program = (here.parent / "Program.cs").read_text(encoding="utf-8")
chars = set(chr(c) for c in range(32, 127)) | {c for c in program if ord(c) > 126}
chars.update("汐屿安装器给屏幕留一点空白把好正在稍等马上完差再试次清楚选位置几秒就成安静功能")
font = TTFont(source)
cmap = font.getBestCmap()
missing = sorted(c for c in chars if ord(c) not in cmap and not c.isspace())
if missing:
    print("Display face lacks: " + " ".join(missing))
options = subset.Options()
options.name_IDs = ["*"]
options.name_languages = ["*"]
options.notdef_glyph = True
options.notdef_outline = True
options.recalc_timestamp = False
subsetter = subset.Subsetter(options=options)
subsetter.populate(text="".join(sorted(chars)))
subsetter.subset(font)
font.save(out)
print("Saved %s (%d bytes, %d glyphs, %d UI characters)" % (out, out.stat().st_size, len(font.getGlyphOrder()), len(chars)))
