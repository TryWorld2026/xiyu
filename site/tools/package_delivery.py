"""打包汐屿官网本地完整交付：只收最终文件，排除草稿、旧备份与压缩包自身。"""
from __future__ import annotations

import hashlib
import os
import shutil
import zipfile
from pathlib import Path

BASE = Path(__file__).resolve().parents[1]
DIST = BASE / "dist"
NAME = "xiyu-official-site-v1.0.zip"
EXCLUDED_DIRS = {"dist", "_work", "__pycache__"}
EXCLUDED_FILES = {"_baseline_hero.png"}
EXCLUDED_SUFFIXES = {".pyc", ".tmp"}
ROOT_IN_ZIP = "xiyu-official-site"


def included(path: Path) -> bool:
    rel = path.relative_to(BASE)
    return (path.is_file() and not any(p in EXCLUDED_DIRS for p in rel.parts[:-1])
            and path.name not in EXCLUDED_FILES and path.suffix.lower() not in EXCLUDED_SUFFIXES)


def main() -> None:
    DIST.mkdir(exist_ok=True)
    tmp = DIST / (NAME + ".building")
    files = sorted(p for p in BASE.rglob("*") if included(p))
    with zipfile.ZipFile(tmp, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for p in files:
            arc = (Path(ROOT_IN_ZIP) / p.relative_to(BASE)).as_posix()
            zf.write(p, arc)
    with zipfile.ZipFile(tmp) as zf:
        bad = zf.testzip()
        if bad:
            raise SystemExit(f"压缩包校验失败：{bad}")
        names = zf.namelist()
        if len(names) != len(files) or any("/_work/" in n or "/dist/" in n for n in names):
            raise SystemExit("压缩包成员清单与预期不一致。")
    target = DIST / NAME
    os.replace(tmp, target)

    digest = hashlib.sha256()
    with target.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1024 * 1024), b""):
            digest.update(chunk)
    hexdigest = digest.hexdigest()
    (DIST / "SHA256SUMS.txt").write_text(f"{hexdigest}  {NAME}\n", encoding="ascii")

    # 两张验收总览板同时放到交付目录，方便直接打开；它们已经在 ZIP 的 verification/ 内。
    copied = []
    for src_name, dst_name in [("preview-desktop.jpg", "效果总览-桌面.jpg"), ("preview-mobile.jpg", "效果总览-移动.jpg")]:
        src, dst = BASE / "verification" / src_name, DIST / dst_name
        shutil.copyfile(src, dst)
        copied.append(dst)

    print(f"{target}\n{sizes(target):.2f} MiB · {len(files)} 个文件 · SHA-256 {hexdigest}")
    for p in copied:
        print(f"{p} · {sizes(p):.2f} MiB")


def sizes(path: Path) -> float:
    return path.stat().st_size / 1024 / 1024


if __name__ == "__main__":
    main()
