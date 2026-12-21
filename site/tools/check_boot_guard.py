"""Regression check for the first paint of the official site.

Run: python tools/check_boot_guard.py          (local preview)
     python tools/check_boot_guard.py --live   (real public domain)

The page keeps the archived Payathon DOM as its runtime, so the brand layer
must cover that DOM until it has been rewritten. Both official scripts travel
inline with the document. This check intercepts the test document, postpones
only its final boot call, and verifies what a visitor sees in that gap.
"""
from __future__ import annotations

import asyncio
import base64
import json
import socket
import subprocess
import sys
import time
import urllib.request
from datetime import datetime, timedelta, timezone
from pathlib import Path

from PIL import Image
from playwright.async_api import async_playwright

ROOT = Path(__file__).resolve().parents[1]
LIVE = "--live" in sys.argv[1:]
OUT = ROOT / "verification" / ("production" if LIVE else "boot")
OUT.mkdir(parents=True, exist_ok=True)
REPORT = ROOT / "verification" / ("live-boot-guard-report.json" if LIVE else "boot_guard_report.json")
PREFIX = "live-" if LIVE else ""
CHECKS: list[dict] = []


def check(name: str, passed: bool, detail: object = "") -> None:
    CHECKS.append({"name": name, "passed": bool(passed), "detail": detail})
    print(f"[{'PASS' if passed else 'FAIL'}] {name} | {detail}", flush=True)


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


PORT = free_port()
URL = "https://xiyu.tryworld.com.cn/" if LIVE else f"http://127.0.0.1:{PORT}/"
server = None
if not LIVE:
    server = subprocess.Popen(
        [sys.executable, str(ROOT / "tools" / "serve.py"), "--port", str(PORT), "--no-open"],
        cwd=str(ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT,
    )
    for _ in range(100):
        try:
            with urllib.request.urlopen(URL, timeout=0.5) as response:
                if response.status == 200:
                    break
        except Exception:
            time.sleep(0.1)
    else:
        server.terminate()
        raise RuntimeError("local preview server did not start")


async def run_browser(source: str) -> dict:
    # The critical rules must arrive inline, before any archived runtime script.
    guard_at = source.find('id="xiyu-boot-guard"')
    # The optimized shell keeps only a few archived scripts. Locate the first
    # executable one rather than a retired vendor URL from the full archive.
    first_runtime = source.find("<script>", guard_at)
    check("guard is inline and precedes archived runtime", 0 < guard_at < first_runtime,
          {"guard_at": guard_at, "first_runtime": first_runtime})
    check("guard paints a full-screen brand curtain before boot",
          all(token in source[guard_at:first_runtime] for token in
              ['html::before', 'html::after', 'content:"XIYU"', 'html:not([data-xiyu-booted])']))

    metrics: dict = {}
    async with async_playwright() as pw:
        browser = await pw.chromium.launch(channel="msedge", headless=True)
        context = await browser.new_context(
            viewport={"width": 959, "height": 942}, locale="zh-CN",
            timezone_id="Asia/Shanghai", color_scheme="dark",
        )
        page = await context.new_page()
        errors: list[dict] = []
        phase = {"value": "held"}
        def record_page_error(error):
            errors.append({"phase": phase["value"], "message": str(error),
                           "stack": (getattr(error, "stack", "") or "")[:1600]})
        page.on("pageerror", record_page_error)
        cdp = await context.new_cdp_session(page)
        invoke = "window.xiyuBootNow();delete window.xiyuBootNow;"
        held_invoke = "window.__xyHeldBoot=window.xiyuBootNow;window.xiyuBootNow=undefined;delete window.xiyuBootNow;"
        fallback = 'if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",bootFaithful,{once:true});else bootFaithful();'
        assert source.count(invoke) == 1, "inline boot call missing or ambiguous"
        assert source.count(fallback) == 1, "boot fallback listener missing or ambiguous"
        held_document = source.replace(fallback, "/* regression gate: release the boot only when the observer allows it */").replace(invoke, held_invoke).encode("utf-8")

        async def serve_held_document(route):
            if route.request.resource_type == "document" and route.request.url == URL:
                await route.fulfill(status=200, headers={"content-type": "text/html; charset=utf-8"},
                                    body=held_document)
            else:
                await route.continue_()

        await page.route(URL, serve_held_document)
        released = {"held_function": False, "called": False}
        try:
            await page.goto(URL, wait_until="commit", timeout=15000)
            # The guarded DOM is complete and archived modules have had time to
            # initialize, but the call that replaces their content is postponed.
            await page.wait_for_function(
                "() => ['interactive', 'complete'].includes(document.readyState) && !document.documentElement.dataset.xiyuBooted",
                timeout=15000,
            )
            await page.wait_for_timeout(1400)
            curtain = await page.evaluate(
                """() => {
                  const root = document.documentElement;
                  const before = getComputedStyle(root, '::before');
                  const after = getComputedStyle(root, '::after');
                  const rect = {x: 0, y: 0, width: innerWidth, height: innerHeight};
                  return {
                    booted: root.dataset.xiyuBooted || null,
                    screen: [innerWidth, innerHeight],
                    backdrop: {position: before.position, inset: before.inset, opacity: before.opacity,
                               visibility: before.visibility, zIndex: before.zIndex, pointerEvents: before.pointerEvents},
                    wordmark: {content: after.content, color: after.color, opacity: after.opacity,
                               visibility: after.visibility, position: after.position, zIndex: after.zIndex},
                    overflow: getComputedStyle(root).overflow, rect
                  };
                }"""
            )
            metrics["held_runtime"] = curtain
            # The held document is intentionally still loading its archived
            # fonts, so take this frame directly from CDP without font waits.
            frame = await cdp.send("Page.captureScreenshot", {"format": "png"})
            (OUT / f"{PREFIX}loading-curtain.png").write_bytes(base64.b64decode(frame["data"]))
            check("boot curtain is active while the brand script is loading",
                  curtain["booted"] is None and curtain["backdrop"]["position"] == "fixed"
                  and curtain["backdrop"]["opacity"] == "1" and curtain["backdrop"]["visibility"] == "visible"
                  and int(curtain["backdrop"]["zIndex"]) >= 2147483000
                  and curtain["overflow"] == "hidden" and curtain["rect"] ==
                  {"x": 0, "y": 0, "width": 959, "height": 942}, curtain["backdrop"])
            check("official XIYU wordmark is the only foreground during loading",
                  curtain["wordmark"]["content"] == '"XIYU"' and curtain["wordmark"]["opacity"] == "1"
                  and curtain["wordmark"]["visibility"] == "visible", curtain["wordmark"])

            # Measure the saved frame: dark warm field with pale centred letters,
            # not the blue archived page or a blank black rectangle.
            with Image.open(OUT / f"{PREFIX}loading-curtain.png") as shot:
                rgb = shot.convert("RGB")
                pixels = list(rgb.getdata())
                bright_pale = sum(r > 210 and g > 185 and b > 155 for r, g, b in pixels)
                bright_blue = sum(b > 160 and b > r + 35 for r, g, b in pixels)
                corners = [rgb.getpixel(xy) for xy in [(8, 8), (950, 8), (8, 933), (950, 933)]]
                metrics["loading_frame"] = {
                    "size": list(rgb.size), "bright_pale_pixels": bright_pale,
                    "bright_blue_pixels": bright_blue, "corners_rgb": corners,
                }
            check("first-paint pixels show pale wordmark on dark field, without legacy blue",
                  metrics["loading_frame"]["size"] == [959, 942]
                  and bright_pale > 1200 and bright_blue < 20
                  and all(max(rgb_) < 45 for rgb_ in corners),
                  metrics["loading_frame"])
        finally:
            released = await page.evaluate("""() => {
                const held = typeof window.__xyHeldBoot === 'function';
                if (!held) return {held_function: false, called: false};
                try {
                    window.__xyHeldBoot();
                    return {held_function: true, called: true, booted: document.documentElement.dataset.xiyuBooted || null};
                } catch (error) {
                    return {held_function: true, called: false, error: String(error), stack: error.stack || ''};
                }
            }""")
            phase["value"] = "released" if released.get("called") else "held"
            print("Held boot release:", json.dumps(released, ensure_ascii=False), flush=True)

        await page.wait_for_function("document.documentElement.dataset.xiyuBooted === 'true'", timeout=30000)
        reveal_started = time.monotonic()
        await page.wait_for_function(
            "(() => { const title = document.querySelector('.xy-hero-copy h2'); return title && getComputedStyle(title).visibility === 'visible'; })()",
            timeout=20000,
        )
        metrics["release_to_hero_visible_seconds"] = round(time.monotonic() - reveal_started, 2)
        await page.wait_for_timeout(4300)
        loaded = await page.evaluate(
            """() => {
              const root = document.documentElement;
              const before = getComputedStyle(root, '::before');
              const after = getComputedStyle(root, '::after');
              const title = document.querySelector('.xy-hero-copy h2');
              return {
                booted: root.dataset.xiyuBooted, title: document.title,
                curtain: [before.opacity, before.visibility, after.opacity, after.visibility],
                heroTitle: title ? title.textContent : null,
                heroVisible: title ? getComputedStyle(title).visibility : null,
                overflow: getComputedStyle(root).overflow,
              };
            }"""
        )
        metrics["loaded"] = loaded
        await page.screenshot(path=str(OUT / f"{PREFIX}loaded-959.png"), timeout=15000)
        check("curtain fades away after the official page is fully composed",
              loaded["booted"] == "true" and loaded["curtain"] == ["0", "hidden", "0", "hidden"]
              and loaded["overflow"] != "hidden", loaded)
        check("visitor reaches the official hero, not archived content",
              "留一点空白" in loaded["title"] and loaded["heroTitle"] == "给屏幕，留一点空白。"
              and loaded["heroVisible"] == "visible", {k: loaded[k] for k in ["title", "heroTitle", "heroVisible"]})
        released_errors = [item for item in errors if item["phase"] == "released"]
        metrics["browser_errors"] = errors
        check("no uncaught browser errors after inline boot release", not released_errors, released_errors)
        metrics["held_then_released"] = released
        metrics["browser"] = browser.version
        await browser.close()
    return metrics


metrics: dict = {}
fatal = None
try:
    if LIVE:
        import requests
        response = requests.get(URL, timeout=30)
        response.raise_for_status()
        source = response.content.decode("utf-8")
    else:
        source = (ROOT / "index.html").read_text(encoding="utf-8")
    metrics = asyncio.run(run_browser(source))
except Exception as exc:
    fatal = f"{type(exc).__name__}: {exc}"
finally:
    if server:
        server.terminate()
        try:
            server.wait(timeout=5)
        except subprocess.TimeoutExpired:
            server.kill()

if fatal:
    check("regression run completed", False, fatal)
passed = sum(item["passed"] for item in CHECKS)
report = {
    "checked_at": datetime.now(timezone(timedelta(hours=8))).isoformat(timespec="seconds"),
    "target": URL,
    "status": "passed" if passed == len(CHECKS) else "failed",
    "passed": passed, "total": len(CHECKS), "checks": CHECKS, "metrics": metrics,
    "screenshots": [
        f"{OUT.relative_to(ROOT / 'verification').as_posix()}/{PREFIX}loading-curtain.png",
        f"{OUT.relative_to(ROOT / 'verification').as_posix()}/{PREFIX}loaded-959.png",
    ],
}
REPORT.write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8")
print(f"RESULT boot guard {passed}/{len(CHECKS)} passed")
sys.exit(0 if passed == len(CHECKS) else 1)
