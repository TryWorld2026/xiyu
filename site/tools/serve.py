"""汐屿官网 · 暗色 Payathon 底版：本地预览服务（仅标准库）。

用法：
    python tools/serve.py --open
    python tools/serve.py --port 8792 --no-open

只监听 127.0.0.1。保留原逆向投影的根路径映射（/_astro、/next），
不修改任何原始 Payathon 工程。
"""
from __future__ import annotations

import argparse
import gzip
import mimetypes
import os
import pathlib
import re
import threading
import webbrowser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote, urlsplit

try:
    import brotli
except ImportError:  # stdlib gzip remains available
    brotli = None

BASE = pathlib.Path(__file__).resolve().parents[1]
ROOT = BASE
for ext, mime in {
    ".js": "text/javascript; charset=utf-8", ".mjs": "text/javascript; charset=utf-8",
    ".css": "text/css; charset=utf-8", ".html": "text/html; charset=utf-8",
    ".json": "application/json; charset=utf-8", ".webp": "image/webp", ".svg": "image/svg+xml",
    ".woff": "font/woff", ".woff2": "font/woff2", ".ttf": "font/ttf", ".otf": "font/otf",
    ".wasm": "application/wasm", ".map": "application/json", ".png": "image/png",
    ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".ico": "image/x-icon",
}.items():
    mimetypes.add_type(mime, ext)


_CACHE = {}
_COMPRESSIBLE = {".html", ".css", ".js", ".json", ".svg", ".txt", ".xml"}


def encoded_file(path, encoding):
    """Small in-memory cache; never changes the source files on disk."""
    stat = os.stat(path)
    key = (path, stat.st_mtime_ns, stat.st_size, encoding)
    data = _CACHE.get(key)
    if data is None:
        raw = pathlib.Path(path).read_bytes()
        data = brotli.compress(raw, quality=6) if encoding == "br" else gzip.compress(raw, 6, mtime=0)
        _CACHE[key] = data
    return data


class PreviewHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def guess_type(self, path):
        # Some mirrored CDN objects are images under extensionless names.
        try:
            with open(path, "rb") as fh:
                head = fh.read(768)
            sig = head.lstrip(b"\xef\xbb\xbf \t\r\n")
            if sig.startswith(b"<svg") or (sig.startswith((b"<?xml", b"<!--", b"<!DOCTYPE svg")) and b"<svg" in head):
                return "image/svg+xml"
            if head[:4] == b"RIFF" and head[8:12] == b"WEBP":
                return "image/webp"
            if head.startswith(b"\x89PNG\r\n\x1a\n"):
                return "image/png"
            if head.startswith(b"\xff\xd8\xff"):
                return "image/jpeg"
            if head[:6] in (b"GIF87a", b"GIF89a"):
                return "image/gif"
            if head[:4] == b"\x00\x00\x01\x00":
                return "image/x-icon"
        except OSError:
            pass
        return super().guess_type(path)

    def translate_path(self, path):
        raw = unquote(urlsplit(path).path)
        parts = []
        for part in raw.split("/"):
            if part in ("", ".", ".."):
                continue
            parts.append(re.sub(r'[<>:"|?*]', "_", part))
        target = ROOT.joinpath(*parts)
        try:
            target.resolve().relative_to(ROOT.resolve())
        except Exception:
            target = ROOT
        return str(target)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        super().end_headers()

    def do_GET(self):
        route = urlsplit(self.path).path
        if route in ("/", "/index.html", "/community/events/payathon-2026", "/community/events/payathon-2026/"):
            self.path = "/index.html"
        elif route.startswith("/_astro/") or route.startswith("/next/"):
            self.path = "/vendor/aipay.alipay.com" + route
        fs = self.translate_path(self.path)
        if os.path.isfile(fs) and pathlib.Path(fs).suffix.lower() in _COMPRESSIBLE and not self.headers.get("Range"):
            accepted = self.headers.get("Accept-Encoding", "")
            encoding = None
            def accepts(token):
                match = re.search(r"(?:^|,)\s*" + token + r"\s*(?:;\s*q=([0-9.]+))?\s*(?:,|$)", accepted)
                return bool(match and float(match.group(1) or 1) > 0)
            if brotli and accepts("br"):
                encoding = "br"
            elif accepts("gzip"):
                encoding = "gzip"
            if encoding:
                body = encoded_file(fs, encoding)
                self.send_response(200)
                self.send_header("Content-Type", self.guess_type(fs))
                self.send_header("Content-Encoding", encoding)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Vary", "Accept-Encoding")
                self.end_headers()
                self.wfile.write(body)
                return
        return super().do_GET()

    def log_message(self, fmt, *args):
        if self.path.startswith("/official/") or self.path in ("/", "/index.html"):
            print("[xiyu] " + (fmt % args), flush=True)


def main():
    ap = argparse.ArgumentParser(description="汐屿官网本地预览（127.0.0.1 only）")
    ap.add_argument("--port", type=int, default=int(os.environ.get("XIYU_PREVIEW_PORT", "8792")))
    ap.add_argument("--open", action="store_true", help="启动后在默认浏览器打开")
    ap.add_argument("--no-open", action="store_true", help="不自动打开浏览器")
    ns = ap.parse_args()
    if not (ROOT / "index.html").is_file():
        raise SystemExit("未找到 index.html，请保留完整工程目录。")
    try:
        server = ThreadingHTTPServer(("127.0.0.1", ns.port), PreviewHandler)
    except OSError as exc:
        raise SystemExit(f"端口 {ns.port} 无法监听：{exc}\n可尝试：python tools/serve.py --port 8793 --open")
    url = f"http://127.0.0.1:{ns.port}/"
    print(f"汐屿官网 · 本地完整站点\n预览地址：{url}\nCtrl+C 停止；关闭窗口不受影响。", flush=True)
    if ns.open and not ns.no_open:
        threading.Timer(0.6, webbrowser.open, args=(url,)).start()
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
