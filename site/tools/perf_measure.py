"""Read-only cold-cache timing/transfer benchmark for the XIYU official site.

    python tools/perf_measure.py --url http://127.0.0.1:8794/ --label baseline-local
    python tools/perf_measure.py --url https://xiyu.tryworld.com.cn/ --throttle fast3g

The browser is Microsoft Edge, 1440x1000, a fresh cache, zh-CN, headless.
`fast3g` emulates 150 ms RTT / 1.6 Mbps down / 750 kbps up plus 4x CPU slowdown.
No install package or external release attachment is requested.
"""
from __future__ import annotations

import argparse
import json
import statistics
import time
from collections import defaultdict
from datetime import datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUT = ROOT / "verification" / "performance"

OBSERVER = r"""
window.__xiyuPerf = {lcp:0, cls:0, longtasks:[], shifts:[], paint:{}};
new PerformanceObserver(list => { for (const e of list.getEntries()) window.__xiyuPerf.lcp = Math.max(window.__xiyuPerf.lcp, e.startTime); }).observe({type:'largest-contentful-paint', buffered:true});
new PerformanceObserver(list => { for (const e of list.getEntries()) if (!e.hadRecentInput) { window.__xiyuPerf.cls += e.value; window.__xiyuPerf.shifts.push({t:e.startTime,v:e.value}); } }).observe({type:'layout-shift', buffered:true});
new PerformanceObserver(list => { for (const e of list.getEntries()) window.__xiyuPerf.longtasks.push({t:e.startTime,d:e.duration}); }).observe({type:'longtask', buffered:true});
new PerformanceObserver(list => { for (const e of list.getEntries()) if (['first-paint','first-contentful-paint'].includes(e.name)) window.__xiyuPerf.paint[e.name] = e.startTime; }).observe({type:'paint', buffered:true});
"""

SNAPSHOT = r"""
() => {
  const nav = performance.getEntriesByType('navigation')[0];
  const fcp = performance.getEntriesByName('first-contentful-paint')[0];
  const guard = document.getElementById('xiyu-boot-guard');
  const copy = document.querySelector('.xy-hero-copy h2');
  const lockup = document.querySelector('.xy-hero-lockup');
  const cs = copy ? getComputedStyle(copy) : null;
  return {
    now: Math.round(performance.now()),
    timeOrigin: performance.timeOrigin,
    readyState: document.readyState,
    booted: document.documentElement?.dataset?.xiyuBooted || '',
    title: document.title,
    fcp: fcp ? Math.round(fcp.startTime) : null,
    guardPresent: !!guard,
    heroVisible: !!copy && cs.visibility === 'visible' && cs.display !== 'none' && copy.getBoundingClientRect().height > 20,
    lockupVisible: !!lockup && getComputedStyle(lockup).visibility === 'visible',
    canvases: document.querySelectorAll('canvas').length,
    images: document.images.length,
    imagesComplete: [...document.images].filter(i => i.complete && i.naturalWidth > 0).length,
    fontsStatus: document.fonts?.status || '',
    nav: nav ? {responseStart:Math.round(nav.responseStart), domInteractive:Math.round(nav.domInteractive), domContentLoadedEnd:Math.round(nav.domContentLoadedEventEnd), loadEventEnd:Math.round(nav.loadEventEnd), transferSize:nav.transferSize, encodedBodySize:nav.encodedBodySize} : null,
    observer: window.__xiyuPerf || null,
    resources: performance.getEntriesByType('resource').map(r => ({name:r.name,initiatorType:r.initiatorType,transferSize:r.transferSize,encodedBodySize:r.encodedBodySize,decodedBodySize:r.decodedBodySize,duration:Math.round(r.duration),start:Math.round(r.startTime)}))
  };
}
"""


def finite(v):
    return isinstance(v, (int, float)) and v < 1e12


def measure(url, throttle, timeout_s, settle_ms):
    args = argparse.Namespace()
    del args
    start_wall = time.monotonic()
    data = {"url": url, "throttle": throttle, "viewport": [1440, 1000], "cache": "fresh browser context",
            "edge": None, "samples": [], "requests": {}, "responses": []}
    requests = {}
    response_errors = []
    failed = []
    page_errors = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel="msedge", headless=True)
        data["edge"] = browser.version
        ctx = browser.new_context(viewport={"width": 1440, "height": 1000}, locale="zh-CN", timezone_id="Asia/Shanghai")
        ctx.add_init_script(OBSERVER)
        page = ctx.new_page()
        page.on("request", lambda r: requests.setdefault(r.url, {"type": r.resource_type, "url": r.url}))
        page.on("response", lambda r: response_errors.append((r.status, r.url)) if r.status >= 400 else None)
        page.on("requestfailed", lambda r: failed.append((r.url, r.failure)))
        page.on("pageerror", lambda e: page_errors.append(str(e)))
        if throttle:
            cdp = ctx.new_cdp_session(page)
            cdp.send("Network.enable")
            cdp.send("Network.setCacheDisabled", {"cacheDisabled": True})
            cdp.send("Network.emulateNetworkConditions", {"offline": False, "latency": 150, "downloadThroughput": 1_600_000 / 8, "uploadThroughput": 750_000 / 8, "connectionType": "cellular3g"})
            cdp.send("Emulation.setCPUThrottlingRate", {"rate": 4})
        t0 = time.monotonic()
        try:
            page.goto(url, wait_until="commit", timeout=timeout_s * 1000)
        except Exception as exc:
            data["navigation_error"] = f"{type(exc).__name__}: {exc}"
        # Sample only transitions. Snapshot evaluation is cheap; each request is data, never an instruction.
        deadline = time.monotonic() + timeout_s
        last = None
        while time.monotonic() < deadline:
            try:
                s = page.evaluate(SNAPSHOT)
            except Exception as exc:
                s = {"error": f"{type(exc).__name__}: {exc}"}
            last = s
            flags = (s.get("booted"), s.get("heroVisible"), s.get("readyState"), s.get("fontsStatus"))
            if not data["samples"] or flags != last_flags or (s.get("now", 0) - data["samples"][-1].get("now", 0) >= 5000):
                brief = {k: s.get(k) for k in ("now", "readyState", "booted", "heroVisible", "fcp", "canvases", "images", "imagesComplete", "fontsStatus")}
                brief["wallMs"] = round((time.monotonic() - t0) * 1000)
                data["samples"].append(brief)
            last_flags = flags
            if s.get("readyState") == "complete" and s.get("observer", {}).get("lcp", 0) > 0:
                # Allow the final LCP candidate and late layout/dynamic work to settle.
                page.wait_for_timeout(settle_ms)
                # The optimized shell delivers its brand layer first and imports
                # the retained visual scenes as progressive enhancements. Count
                # those assets too: stop only after every scene has loaded (or
                # reported its failure), not at window.load alone.
                if page.evaluate("Boolean(document.getElementById('xiyu-faithful-inline'))"):
                    page.wait_for_function(
                        "() => ['ready', 'error'].includes(document.documentElement.dataset.xiyuEnhanced)",
                        timeout=45000,
                    )
                    page.wait_for_timeout(800)
                last = page.evaluate(SNAPSHOT)
                break
            page.wait_for_timeout(250)
        data["wallMs"] = round((time.monotonic() - t0) * 1000)
        data["totalWallMs"] = round((time.monotonic() - start_wall) * 1000)
        data["final"] = last or {}
        data["request_failed"] = failed
        data["http_errors"] = response_errors
        data["pageerrors"] = page_errors
        data["requests"] = list(requests.values())
        browser.close()

    resources = data["final"].get("resources", [])
    data["resource_count"] = len(resources)
    data["request_count"] = len(data["requests"])
    data["transfer_bytes"] = sum(r.get("transferSize", 0) for r in resources)
    data["encoded_body_bytes"] = sum(r.get("encodedBodySize", 0) for r in resources)
    data["decoded_body_bytes"] = sum(r.get("decodedBodySize", 0) for r in resources)
    by_type = defaultdict(lambda: {"count": 0, "transfer": 0, "decoded": 0})
    for req in data["requests"]:
        row = by_type[req["type"]]
        row["count"] += 1
    for r in resources:
        typ = r.get("initiatorType", "other")
        if typ in by_type:
            by_type[typ]["transfer"] += r.get("transferSize", 0)
            by_type[typ]["decoded"] += r.get("decodedBodySize", 0)
    data["by_request_type"] = dict(sorted(by_type.items()))
    # Resource entries do not carry initiator type for all types; include URL groups too.
    groups = defaultdict(lambda: {"count": 0, "transfer": 0, "decoded": 0, "duration": []})
    for r in resources:
        path = urlsplit(r["name"]).path
        group = "/official/" if path.startswith("/official/") else "/_astro/" if path.startswith("/_astro/") else "/vendor/" if path.startswith("/vendor/") else "/next/" if path.startswith("/next/") else "/offline/" if path.startswith("/offline/") else "document-or-other"
        g = groups[group]
        g["count"] += 1
        g["transfer"] += r.get("transferSize", 0)
        g["decoded"] += r.get("decodedBodySize", 0)
        g["duration"].append(r.get("duration", 0))
    data["by_path_group"] = {k: {**v, "p95Duration": round(statistics.quantiles(v["duration"], n=20)[18], 1) if len(v["duration"]) >= 2 else v["duration"][:1]} for k, v in groups.items()}
    data["top_transfer"] = sorted([{"url": r["name"], "initiator": r.get("initiatorType"), "transfer": r.get("transferSize", 0), "decoded": r.get("decodedBodySize", 0), "start": r.get("start", 0), "duration": r.get("duration", 0)} for r in resources], key=lambda x: x["transfer"], reverse=True)[:20]
    obs = data["final"].get("observer", {}) or {}
    data["metrics"] = {
        "fcpMs": data["final"].get("fcp"),
        "lcpMs": obs.get("lcp"),
        "cls": round(obs.get("cls", 0), 5),
        "longTaskCount": len(obs.get("longtasks", [])),
        "longTaskMs": round(sum(x["d"] for x in obs.get("longtasks", [])), 1),
        "domContentLoadedMs": (data["final"].get("nav") or {}).get("domContentLoadedEnd"),
        "loadMs": (data["final"].get("nav") or {}).get("loadEventEnd"),
        "firstHeroObservedWallMs": next((x["wallMs"] for x in data["samples"] if x.get("heroVisible")), None),
        "firstGuardObservedWallMs": next((x["wallMs"] for x in data["samples"] if x.get("booted")), None),
        "requests": data["request_count"],
        "transferBytes": data["transfer_bytes"],
        "decodedBytes": data["decoded_body_bytes"],
        "browserErrors": len(failed) + len(page_errors) + len(data["http_errors"]),
    }
    return data


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--url", default="http://127.0.0.1:8794/")
    ap.add_argument("--label", default="baseline")
    ap.add_argument("--throttle", choices=("none", "fast3g"), default="none")
    ap.add_argument("--timeout", type=int, default=120)
    ap.add_argument("--settle-ms", type=int, default=1500)
    ap.add_argument("--out", type=Path, default=None)
    a = ap.parse_args()
    print(f"Measuring {a.url} ({a.throttle}, fresh Edge context)…", flush=True)
    result = measure(a.url, None if a.throttle == "none" else a.throttle, a.timeout, a.settle_ms)
    result["label"] = a.label
    result["measured_at"] = datetime.now(timezone(timedelta(hours=8))).isoformat(timespec="seconds")
    out = a.out or (DEFAULT_OUT / f"{a.label}.json")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    summary = {"label": a.label, "url": a.url, "throttle": a.throttle, "wallMs": result["wallMs"], "metrics": result["metrics"],
               "by_request_type": result["by_request_type"], "by_path_group": result["by_path_group"], "samples": result["samples"],
               "http_errors": result["http_errors"], "pageerrors": result["pageerrors"], "failed_count": len(result["request_failed"]), "report": str(out)}
    print(json.dumps(summary, ensure_ascii=False, indent=2))
