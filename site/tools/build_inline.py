#!/usr/bin/env python3
"""Refresh the single inline XIYU runtime in an already-guarded index.html.

The original cloned page stays intact before the release data. Only the
release JSON and the authored official layer are embedded at the end.
"""
from __future__ import annotations

import argparse
import hashlib
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MARKER = '<script id="xiyu-release-inline">'
END = "</body></html>"
CLOSING = (
    '\n</script><script>if(typeof window.xiyuBootNow==="function")'
    "{window.xiyuBootNow();delete window.xiyuBootNow;}</script>"
)


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--template", type=Path, default=ROOT / "index.html")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    template = args.template.resolve()
    original = template.read_text(encoding="utf-8")
    if original.count(MARKER) != 1:
        raise SystemExit(f"expected one inline marker in {template}")
    prefix = original[: original.index(MARKER)]
    release = (ROOT / "official/release-data.js").read_text(encoding="utf-8")
    runtime = (ROOT / "official/xiyu-faithful.js").read_text(encoding="utf-8")
    for name, source in (("release", release), ("runtime", runtime)):
        if "</script" in source.lower() or "<!--" in source:
            raise SystemExit(f"{name}: unsafe inline terminator")
    result = (
        prefix
        + MARKER
        + "\n"
        + release
        + '\n</script><script id="xiyu-faithful-inline">\n'
        + runtime
        + CLOSING
        + END
        + "\n"
    )
    data = result.encode("utf-8")
    for token, count in (
        ("<!DOCTYPE html>", 1),
        (MARKER, 1),
        ('<script id="xiyu-faithful-inline">', 1),
        ("id=\"xiyu-boot-guard\"", 1),
        ("</html>", 1),
    ):
        actual = result.count(token)
        if actual != count:
            raise SystemExit(f"unexpected {token!r} count: {actual}")
    if result[-len(END) - 1 :] != END + "\n":
        raise SystemExit("unexpected document ending")
    candidate = ROOT / "_work" / "index.inline-candidate.html"
    candidate.parent.mkdir(exist_ok=True)
    candidate.write_bytes(data)
    print(f"prefix chars={len(prefix)}, release chars={len(release)}, runtime chars={len(runtime)}")
    print(f"candidate bytes={len(data)} sha256={digest(data)}")
    if args.write:
        target = ROOT / "index.html"
        target.write_bytes(data)
        if digest(target.read_bytes()) != digest(data):
            raise SystemExit("written index digest mismatch")
        print(f"written {target}")


if __name__ == "__main__":
    main()
