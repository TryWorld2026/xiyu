"""Package the faithful XIYU edition without drafts, caches or prior archives."""
from __future__ import annotations
import hashlib
import shutil
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
ARCHIVE = DIST / "xiyu-official-faithful-v1.0.zip"
PREFIX = "xiyu-official-faithful-v1.0"
DIRECTORIES = ("official", "vendor", "offline", "_astro", "next", "tools", "verification")
ROOT_FILES = ("index.html", "README.md", "一键启动.cmd")
EXCLUDED_PARTS = {"__pycache__", "dist", "_work", ".git"}
EXCLUDED_SUFFIXES = {".pyc", ".pyo"}


def files():
    for name in ROOT_FILES:
        yield ROOT / name
    for folder in DIRECTORIES:
        for path in sorted((ROOT / folder).rglob("*")):
            if path.is_file() and not (set(path.relative_to(ROOT).parts) & EXCLUDED_PARTS) and path.suffix not in EXCLUDED_SUFFIXES:
                yield path


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


if __name__ == "__main__":
    DIST.mkdir(exist_ok=True)
    count = 0
    with zipfile.ZipFile(ARCHIVE, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
        for path in files():
            relative = path.relative_to(ROOT)
            arcname = str(PurePosixPath(PREFIX, *relative.parts))
            archive.write(path, arcname)
            count += 1
    for name in ("overview-desktop-1.jpg", "overview-desktop-2.jpg", "overview-mobile-1.jpg", "overview-mobile-2.jpg"):
        shutil.copyfile(ROOT / "verification" / name, DIST / name)
    with zipfile.ZipFile(ARCHIVE) as archive:
        bad = archive.testzip()
        if bad:
            raise SystemExit(f"Corrupt archive member: {bad}")
    checksum = digest(ARCHIVE)
    (DIST / "SHA256SUMS.txt").write_text(f"{checksum}  {ARCHIVE.name}\n", encoding="utf-8")
    print(f"{count} files; {ARCHIVE.stat().st_size:,} bytes; SHA-256 {checksum}")
