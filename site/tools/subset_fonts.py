#!/usr/bin/env python3
"""Subset the shipped XIYU Display font to observed glyphs (plus live digits).

Only Xiyu Display is shipped now: running product UI uses the system UI font,
and the brand/display face is used for Latin wordmarks, figures and selected
Chinese display copy. The observed inventory was harvested from the rendered
page at desktop and mobile sizes, all four island states, and the open release
dialog. Re-harvest it after adding new display copy, then run this tool.

Requires: python -m pip install fonttools brotli
Usage: python tools/subset_fonts.py
"""
from __future__ import annotations
from pathlib import Path
import string
from fontTools import subset

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "official/fonts/_source"
TARGET = ROOT / "official/fonts"
OBSERVED = SOURCE / "display-observed.txt"


def display_characters() -> str:
    observed = OBSERVED.read_text(encoding="utf-8")
    # Timers and counters can display any digit even if a snapshot only saw a
    # few of them. Space is needed for composed display labels.
    return "".join(sorted(set(observed + string.digits + " ")))


def main() -> None:
    chars = display_characters()
    text_file = SOURCE / ".subset-display.txt"
    text_file.write_text(chars, encoding="utf-8")
    src = SOURCE / "xiyu-display.woff2"
    dst = TARGET / "xiyu-display.woff2"
    if not src.exists():
        raise SystemExit(f"missing editable master: {src}")
    args = [
        str(src), f"--text-file={text_file}", f"--output-file={dst}",
        "--flavor=woff2", "--layout-features=*", "--no-hinting",
        "--desubroutinize", "--name-IDs=1,2,3,4,6",
    ]
    subset.main(args)
    print(f"display characters: {len(chars)}")
    print(f"{dst.name}: {src.stat().st_size:,} -> {dst.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
