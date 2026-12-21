"""对真实公网域名做发布后验收；不上传文件、不点击安装包下载。

用法：python tools/verify_live.py [URL]
需要 Python playwright 与 Edge。截图和 JSON 报告写入 verification/production/。
"""
from __future__ import annotations

import json
import sys
from datetime import datetime
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright


BASE = Path(__file__).resolve().parents[1]
OUT = BASE / "verification" / "production"
URL = (sys.argv[1] if len(sys.argv) > 1 else "https://xiyu.tryworld.com.cn/").rstrip("/") + "/"
HOST = urlsplit(URL).hostname
EXPECTED_HASHES = [
    "eb4f44b9d66d850485ef78232647db91cdfb753c8bc93d78e701913b131f3609",
    "96ed45cbf5912cfdac7f50307348341bcaa28e28488dc52b37cd986c934a1473",
]


def observe(page, requests, failures, errors, bad_responses):
    def on_request(request):
        host = urlsplit(request.url).hostname if request.url.startswith(("http://", "https://")) else "(non-http)"
        requests.append({"method": request.method, "host": host, "path": urlsplit(request.url).path,
                         "type": request.resource_type})

    def on_failed(request):
        failures.append({"path": urlsplit(request.url).path, "failure": request.failure})

    def on_console(message):
        if message.type == "error":
            errors.append({"console": message.text[:500]})

    page.on("request", on_request)
    page.on("requestfailed", on_failed)
    page.on("console", on_console)
    page.on("pageerror", lambda error: errors.append({"pageerror": str(error)[:500]}))
    page.on("response", lambda response: bad_responses.append({"path": urlsplit(response.url).path, "status": response.status})
            if response.status >= 400 else None)


def wait_boot(page, ms=5200):
    page.goto(URL, wait_until="load", timeout=90000)
    page.wait_for_selector("html[data-xiyu-booted='true']", timeout=30000)
    page.wait_for_timeout(ms)
    return page.evaluate("document.fonts.ready.then(() => document.documentElement.dataset.xiyuBooted)")


def dialog_facts(page):
    return page.evaluate("""() => {
      const d=document.querySelector('#xy-release-dialog');
      const r=d.getBoundingClientRect(), s=getComputedStyle(d);
      return {open:d.open, modal:d.matches(':modal'), title:d.querySelector('#xy-release-title').innerText.replace(/\\s+/g,' ').trim(),
        rect:[r.left,r.top,r.right,r.bottom].map(x=>Math.round(x)), bg:s.backgroundImage, overflowX:d.scrollWidth-d.clientWidth,
        focused:document.activeElement?.className || '',
        downloads:[...d.querySelectorAll('a.xy-release-download')].map(a=>({text:a.innerText.replace(/\\s+/g,' ').trim(),href:a.href,target:a.target,rel:a.rel})),
        checksum:[...d.querySelectorAll('a')].filter(a=>a.href.endsWith('SHA256SUMS.txt')).map(a=>({href:a.href,text:a.innerText.trim()})),
        hashes:[...d.querySelectorAll('code')].map(c=>c.textContent.trim()).filter(t=>/^[0-9a-f]{64}$/.test(t))};
    }""")


def downloads_ok(facts):
    links = facts["downloads"]
    targets = [urlsplit(link["href"]) for link in links]
    return (len(links) == 2 and all(link["target"] == "_blank" and "noopener" in link["rel"] and "noreferrer" in link["rel"] for link in links)
            and all(target.hostname == "github.com" and "/releases/download/v1.0.0-preview.11/" in target.path for target in targets)
            and any(target.path.endswith("/Xiyu-Setup-v1.0.0-preview.11-x64.exe") for target in targets)
            and any(target.path.endswith("/Xiyu-v1.0.0-preview.11-windows-x64.zip") for target in targets)
            and sorted(facts["hashes"]) == sorted(EXPECTED_HASHES)
            and len(facts["checksum"]) == 1 and facts["checksum"][0]["href"].endswith("/v1.0.0-preview.11/SHA256SUMS.txt"))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    report = {"url": URL, "host": HOST, "checked_at": datetime.now().astimezone().isoformat(timespec="seconds"),
              "browser": "Microsoft Edge headless", "checks": {}, "runtime": {}}
    with sync_playwright() as p:
        browser = p.chromium.launch(channel="msedge", headless=True, args=["--hide-scrollbars"])
        # ---------- Desktop ----------
        desktop = browser.new_context(viewport={"width": 1440, "height": 1000}, locale="zh-CN",
                                      timezone_id="Asia/Shanghai", color_scheme="dark")
        page = desktop.new_page()
        requests, failures, errors, bad = [], [], [], []
        observe(page, requests, failures, errors, bad)
        booted = wait_boot(page)
        identity = page.evaluate("""() => ({title:document.title, lang:document.documentElement.lang,
          hero:document.querySelector('.xy-hero-lockup')?.innerText.replace(/\\s+/g,' ').trim(),
          canvasCount:document.querySelectorAll('canvas').length,
          heroHeroPresent:!!document.querySelector('.payathon-hero'), booted:document.documentElement.dataset.xiyuBooted,
          width:innerWidth, scrollWidth:document.documentElement.scrollWidth, scrollHeight:document.documentElement.scrollHeight,
          fonts:[...document.fonts].filter(f=>f.status==='loaded').map(f=>f.family).filter((v,i,a)=>a.indexOf(v)===i),
          visibleForbidden:[...document.querySelectorAll('a[href*="tryworld"],a[href*="xiyu.tryworld"]')].filter(a=>a.getClientRects().length>0).length})""")
        page.screenshot(path=str(OUT / "production-desktop-hero.png"))
        page.locator("#download").scroll_into_view_if_needed()
        page.wait_for_timeout(900)
        warm = page.evaluate("""() => {const h=document.querySelector('.payathon-site-header'), d=document.querySelector('#download');
          return {downloadBg:getComputedStyle(d).backgroundColor, headerClass:h.className, headerBg:getComputedStyle(h).backgroundColor};}""")
        page.screenshot(path=str(OUT / "production-desktop-download.png"))
        opener = page.locator("#download [data-xy-release-open]")
        opener.click()
        page.wait_for_selector("#xy-release-dialog[open]")
        page.wait_for_timeout(550)
        facts = dialog_facts(page)
        page.screenshot(path=str(OUT / "production-desktop-release-dialog.png"))
        page.keyboard.press("Escape")
        page.wait_for_timeout(400)
        closed = page.evaluate("""() => ({open:document.querySelector('#xy-release-dialog').open,
          locked:document.documentElement.classList.contains('xy-release-open'), focused:document.activeElement?.className||'', y:Math.round(scrollY)})""")
        report["checks"].update({
            "desktop_booted": booted == "true",
            "desktop_identity": identity["title"].startswith("汐屿") and "XIYU" in identity["hero"] and identity["booted"] == "true",
            "desktop_hero_engine": identity["heroHeroPresent"] and identity["canvasCount"] >= 1,
            "desktop_no_overflow": identity["width"] == identity["scrollWidth"] == 1440,
            "official_fonts_loaded": "Xiyu Display" in identity["fonts"] and "Xiyu Sans" in identity["fonts"],
            "desktop_warm_finale": "244, 238, 230" in warm["downloadBg"],
            "desktop_release_dialog": facts["open"] and facts["modal"] and "xy-release-download" in facts["focused"],
            "desktop_release_content": facts["title"].replace(" ", "") == "选一个版本，把桌面留白一点。" and "radial-gradient" in facts["bg"] and max(facts["rect"][2], 0) <= 1440 and (facts["rect"][3] - facts["rect"][1]) > 700 and facts["overflowX"] == 0,
            "desktop_real_links_and_hashes": downloads_ok(facts),
            "desktop_dialog_escape_restores": not closed["open"] and not closed["locked"] and "xy-btn-primary" in closed["focused"] and closed["y"] > 500,
            "desktop_runtime_clean": not failures and not errors and not bad,
        })
        report["runtime"]["desktop"] = {"requests": len(requests), "hosts": sorted({r["host"] for r in requests}),
                                        "failed": failures, "errors": errors, "http_errors": bad}
        report["desktop"] = {"identity": identity, "warm": warm, "dialog": facts, "closed": closed,
                             "external_targets": [{"host": urlsplit(link["href"]).hostname, "path": urlsplit(link["href"]).path} for link in facts["downloads"]]}
        desktop.close()
        # ---------- Mobile ----------
        mobile = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, is_mobile=True,
                                     has_touch=True, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
        page = mobile.new_page()
        mreq, mfail, merr, mbad = [], [], [], []
        observe(page, mreq, mfail, merr, mbad)
        mbooted = wait_boot(page, 4200)
        page.screenshot(path=str(OUT / "production-mobile-hero.png"))
        mdoc = page.evaluate("() => ({width:innerWidth, scrollWidth:document.documentElement.scrollWidth, scrollHeight:document.documentElement.scrollHeight})")
        page.locator("#download").scroll_into_view_if_needed()
        page.wait_for_timeout(900)
        page.screenshot(path=str(OUT / "production-mobile-download.png"))
        mopener = page.locator("#download [data-xy-release-open]")
        mopener.tap()
        page.wait_for_selector("#xy-release-dialog[open]")
        page.wait_for_timeout(550)
        mfacts = dialog_facts(page)
        page.screenshot(path=str(OUT / "production-mobile-release-top.png"))
        page.evaluate("() => {const d=document.querySelector('#xy-release-dialog'); d.scrollTop=d.scrollHeight;}")
        page.wait_for_timeout(350)
        page.screenshot(path=str(OUT / "production-mobile-release-bottom.png"))
        page.locator("#xy-release-dialog [data-xy-release-close]").first.tap()
        page.wait_for_timeout(400)
        mclosed = page.evaluate("() => ({open:document.querySelector('#xy-release-dialog').open, locked:document.documentElement.classList.contains('xy-release-open'), focused:document.activeElement?.className||''})")
        report["checks"].update({
            "mobile_booted": mbooted == "true",
            "mobile_no_document_overflow": mdoc["width"] == mdoc["scrollWidth"] == 390,
            "mobile_release_dialog": mfacts["open"] and mfacts["modal"] and mfacts["rect"][0] >= 0 and mfacts["rect"][2] <= 390 and mfacts["overflowX"] == 0,
            "mobile_real_links_and_hashes": downloads_ok(mfacts),
            "mobile_close_restores": not mclosed["open"] and not mclosed["locked"] and "xy-btn-primary" in mclosed["focused"],
            "mobile_runtime_clean": not mfail and not merr and not mbad,
        })
        report["runtime"]["mobile"] = {"requests": len(mreq), "hosts": sorted({r["host"] for r in mreq}),
                                       "failed": mfail, "errors": merr, "http_errors": mbad}
        report["mobile"] = {"doc": mdoc, "dialog": mfacts, "closed": mclosed,
                            "external_targets": [{"host": urlsplit(link["href"]).hostname, "path": urlsplit(link["href"]).path} for link in mfacts["downloads"]]}
        mobile.close()
        browser.close()
    platform_hosts = {"static.cloudflareinsights.com", "cloudflareinsights.com"}
    runtime_hosts = [report["runtime"]["desktop"]["hosts"], report["runtime"]["mobile"]["hosts"]]
    external_runtime = sorted({h for hosts in runtime_hosts for h in hosts if h != HOST})
    report["external_runtime_hosts"] = external_runtime
    report["platform_note"] = "Cloudflare 边缘可能自动向真实浏览器的 HTML 注入 Web Analytics 探针；此项仅允许这两个托管方分析域。"
    report["checks"]["runtime_only_domain_and_platform_beacon"] = all(set(hosts) <= {HOST} | platform_hosts for hosts in runtime_hosts) and set(external_runtime) <= platform_hosts
    report["status"] = "passed" if all(report["checks"].values()) else "failed"
    report["passed"] = sum(bool(v) for v in report["checks"].values())
    report["total"] = len(report["checks"])
    (OUT / "live-production-report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"status": report["status"], "passed": report["passed"], "total": report["total"],
                      "failed_checks": [k for k, v in report["checks"].items() if not v],
                      "desktop_requests": len(requests), "desktop_hosts": report["runtime"]["desktop"]["hosts"],
                      "mobile_requests": len(mreq), "mobile_hosts": report["runtime"]["mobile"]["hosts"],
                      "failed_requests": failures + mfail, "errors": errors + merr, "http_errors": bad + mbad}, ensure_ascii=False))
    raise SystemExit(0 if report["status"] == "passed" else 1)


if __name__ == "__main__":
    main()
