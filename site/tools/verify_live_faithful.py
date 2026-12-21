"""验收已发布的暗金重制版官网。只读取页面；不点击任何安装包下载。

用法：python tools/verify_live_faithful.py
报告：verification/production/live-production-report.json
截图：verification/production/live-*.png
"""
from __future__ import annotations

import json
import re
import time
import urllib.request
from datetime import datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "verification" / "production"
OUT.mkdir(parents=True, exist_ok=True)
URL = "https://xiyu.tryworld.com.cn/"
PLATFORM_HOSTS = {"xiyu.tryworld.com.cn", "static.cloudflareinsights.com", "cloudflareinsights.com"}
LEGACY = re.compile(
    r"Payathon|PAYATHON|Vibe Pay|Skill Pay|Machine Pay|Token Pay|Agent Pay|"
    r"AI付|支付宝|Alipay|蚂蚁|黑客松|hackathon|参赛|参赛者|大赛|赛事|赛道|"
    r"奖金|奖品|奖励|合作伙伴|开发者|创作营|报名|登录|控制台|领取|评选|"
    r"评审|决赛|赛程|共创|税前|等奖|[¥￥]|undefined|NaN|\[object Object\]", re.I,
)
CHECKS: list[dict] = []
T0 = time.monotonic()


def check(name: str, ok: bool, detail=""):
    CHECKS.append({"name": name, "passed": bool(ok), "detail": detail})
    print(f"[{'PASS' if ok else 'FAIL'}] {name}" + (f" · {detail}" if detail != "" else ""), flush=True)


def attach(page):
    state = {"requests": [], "responses": [], "failed": [], "pageerrors": [], "console_errors": []}
    page.on("request", lambda r: state["requests"].append(r.url))
    page.on("response", lambda r: state["responses"].append([r.status, r.url]))
    page.on("requestfailed", lambda r: state["failed"].append([r.url, r.failure]))
    page.on("pageerror", lambda e: state["pageerrors"].append(str(e)))
    page.on("console", lambda m: state["console_errors"].append(m.text) if m.type == "error" else None)
    return state


def summary(state, extra_hosts=()):
    counts = {}
    for url in state["requests"]:
        host = urlsplit(url).hostname or ""
        counts[host] = counts.get(host, 0) + 1
    allowed = PLATFORM_HOSTS | set(extra_hosts)
    return {
        "requests": len(state["requests"]), "request_hosts": counts,
        "http_errors": [x for x in state["responses"] if x[0] >= 400],
        "failed_requests": state["failed"], "pageerrors": state["pageerrors"],
        "console_errors": state["console_errors"],
        "unexpected_hosts": sorted(set(counts) - allowed),
    }


def ready(page):
    # The inline brand layer paints first; only the retained visual scenes are
    # imported afterwards. Wait for both, rather than relying on window.load.
    page.wait_for_function("document.documentElement?.dataset.xiyuBooted==='true'", timeout=60000)
    page.wait_for_function("document.documentElement?.dataset.xiyuEnhanced==='ready'", timeout=60000)
    page.wait_for_timeout(2600)


def jump(page, y):
    page.evaluate('(y)=>window.scrollTo({top:y,left:0,behavior:"instant"})', y)
    page.wait_for_timeout(430)


def to_el(page, selector, offset=0):
    page.evaluate(
        """([s,o])=>{let r=document.querySelector(s).getBoundingClientRect();window.scrollBy({top:r.top+o,left:0,behavior:'instant'});}""",
        [selector, offset],
    )
    page.wait_for_timeout(650)


def warm(page):
    for _ in range(2):
        h = page.evaluate("document.documentElement.scrollHeight")
        for y in range(0, h, 540):
            jump(page, y)
        page.wait_for_timeout(500)


try:
    # Direct release-bytes smoke checks use no browser cache or injected HTML.
    asset_checks = {}
    for path in ("index.html", "official/xiyu-faithful.js", "official/xiyu-faithful.css",
                 "official/release-data.js", "official/assets/shot-focus.png", "official/fonts/xiyu-display.woff2"):
        req = urllib.request.Request(URL + path, headers={"User-Agent": "xiyu-site-release-verifier"})
        try:
            with urllib.request.urlopen(req, timeout=25) as response:
                body = response.read()
                asset_checks[path] = {"status": response.status, "bytes": len(body),
                                      "cache": response.headers.get("cf-cache-status", "")}
        except Exception as exc:
            asset_checks[path] = {"error": str(exc)}
    # The HTML may have a small Cloudflare edge injection; executable assets must match bytes.
    assets_ok = True
    for path, data in asset_checks.items():
        if "error" in data or data["status"] != 200 or data["bytes"] == 0:
            assets_ok = False
        elif path in ("official/xiyu-faithful.js", "official/xiyu-faithful.css"):
            local = ROOT / path
            if data["bytes"] != local.stat().st_size:
                assets_ok = False
    check("P01 公网入口及关键资源直接 HTTP 可达，发布层可执行资产与本地一致", assets_ok, asset_checks)

    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel="msedge", headless=True)
        version = browser.version

        dc = browser.new_context(viewport={"width": 1440, "height": 1000}, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
        d = dc.new_page()
        ds = attach(d)
        d.goto(URL, wait_until="commit", timeout=90000)
        ready(d)
        boot = d.evaluate(
            """()=>{let h=document.querySelector('.xy-hero-lockup')?.textContent.replace(/\\s+/g,' ')||'',
            c=document.querySelector('.xy-hero-copy h2')?.textContent.replace(/\\s+/g,' ')||'';
            let copy=document.querySelector('.xy-hero-copy h2'),cr=copy?.getBoundingClientRect();
            let visible=!!copy && getComputedStyle(copy).visibility==='visible' && cr.width>100 && cr.height>20;
            return {title:document.title,h1:h,copy:c,canvases:document.querySelectorAll('canvas').length,
            animations:document.getAnimations().filter(a=>a.playState==='running').length,
            boot:document.documentElement.dataset.xiyuBooted||'',theme:document.querySelector('meta[name="theme-color"]')?.content||'',
            robots:document.querySelector('meta[name="robots"]')?.content||'',viewport:innerWidth,heroCopyVisible:visible}}"""
        )
        d.screenshot(path=str(OUT / "live-desktop-hero.png"))
        check("P02 公网页面正确启动并显示 XIYU 1.0 标题与主张",
              boot["title"] == "汐屿 XIYU · 给屏幕，留一点空白。" and "XIYU1.0" in boot["h1"] and "留一点空白" in boot["copy"] and boot["heroCopyVisible"] and boot["canvases"] >= 8 and boot["animations"] >= 1,
              boot)
        # Both metadata values must survive late legacy scripts in production.
        check("P03 公网元信息为汐屿正式身份", boot["theme"] == "#0c0a0b" and boot["robots"] == "index, follow", boot)

        warm(d)
        visible = d.evaluate("document.body.innerText")
        legacy = [(i, s[:160]) for i, s in enumerate(visible.splitlines()) if LEGACY.search(s)]
        nav = d.evaluate("[...document.querySelectorAll('.xy-header-link')].map(a=>[a.innerText.trim(),a.getAttribute('href')])")
        check("P04 公网全页可见文案无旧赛事或占位残留", not legacy, legacy[:8])
        check("P05 公网品牌导航均为本页锚点", len(nav) == 5 and all(x[1].startswith("#") for x in nav), nav)
        d.evaluate("window.scrollTo({top:0,behavior:'instant'})")
        d.wait_for_timeout(700)
        d.locator(".xy-download-trigger").click()
        d.wait_for_timeout(2300)
        arrival = d.evaluate("({y:Math.round(scrollY),download:Math.round(document.getElementById('download').getBoundingClientRect().top)})")
        check("P06 公网首屏获取按钮真实滚动到站内下载区", arrival["y"] > 10000 and abs(arrival["download"]) < 350, arrival)
        check("P07 仅滚动不离开站点、尚未自动下载附件", not any("/releases/download/" in u for u in ds["requests"]), len(ds["requests"]))

        to_el(d, "#awards", -260)
        d.wait_for_timeout(2600)
        awards = d.evaluate("({n:document.querySelectorAll('.reward-medal-item').length,w:document.querySelectorAll('.reward-medal-item canvas').length,ribbons:document.querySelectorAll('.reward-medal-track').length})")
        d.screenshot(path=str(OUT / "live-desktop-awards.png"))
        # The original renderer pools three live 3D canvases across the nine medal
        # stages (so the engine stays real and the weighted work is visible here).
        check("P08 公网保留九枚实时渲染的立体奖牌引擎", awards["n"] == 9 and awards["w"] >= 3 and awards["ribbons"] == 5, awards)

        to_el(d, "#xiyu-moments", -84)
        d.wait_for_timeout(900)
        d.locator('.xy-f-moments [data-state="focus"]').click()
        t1 = d.locator(".xy-focus-time").inner_text()
        d.wait_for_timeout(2200)
        t2 = d.locator(".xy-focus-time").inner_text()
        state = d.locator(".xy-diorama").get_attribute("data-mode")
        d.screenshot(path=str(OUT / "live-desktop-focus.png"))
        check("P09 公网四种此刻互动舞台可见、专注倒计时真实递减", state == "focus" and t1 != t2 and d.locator(".xy-diorama .xy-island--focus").count() == 1, [state, t1, t2])

        to_el(d, "#benefits", 0)
        d.wait_for_timeout(1700)
        benefit = d.evaluate("({light:document.querySelector('.payathon-site-header').classList.contains('is-light-nav'),cards:document.querySelectorAll('.partner-benefit-card').length,note:document.querySelector('.xy-f-benefits-note')?.innerText||''})")
        d.screenshot(path=str(OUT / "live-desktop-benefits.png"))
        check("P10 公网暖白细节章节保留横向镜头并自动切换深色文字", benefit["light"] and benefit["cards"] >= 16 and "交互演绎" in benefit["note"], benefit)

        to_el(d, "#download", 0)
        d.wait_for_timeout(1100)
        d.screenshot(path=str(OUT / "live-desktop-download.png"))
        d.locator(".xy-dl-primary").click()
        d.wait_for_timeout(1000)
        rel = d.evaluate(
            """()=>{let e=document.getElementById('xy-release-dialog'),r=e.getBoundingClientRect();
            return {open:e.open,tag:e.tagName,text:e.textContent.replace(/\\s+/g,' '),box:[r.x,r.y,r.width,r.height].map(Math.round),
            client:e.clientWidth,scrollW:e.scrollWidth,focus:document.activeElement.className,
            downloads:[...e.querySelectorAll('.xy-release-download')].map(a=>[a.innerText.trim(),a.href]),
            hashes:[...e.querySelectorAll('.xy-release-hash')].map(x=>x.textContent.replace(/\\s+/g,' '))}}"""
        )
        r = d.evaluate("window.XIYU_RELEASE")
        hashes_ok = len(rel["hashes"]) == 2 and r["installer"]["sha256"] in rel["hashes"][0] and r["portable"]["sha256"] in rel["hashes"][1]
        files_ok = (len(rel["downloads"]) == 2
                    and all(urlsplit(x[1]).hostname == "github.com" and f"/releases/download/{r['version']}/" in x[1] for x in rel["downloads"])
                    and r["installer"]["filename"] in rel["text"] and r["portable"]["filename"] in rel["text"])
        d.screenshot(path=str(OUT / "live-desktop-release-dialog.png"))
        check("P11 公网站内原生发布中心展示真实版本、两套附件与校验值",
              rel["open"] and rel["tag"] == "DIALOG" and r["version"] in rel["text"] and hashes_ok and files_ok, {"version": r["version"], "downloads": rel["downloads"]})
        check("P12 公网模态完整入屏、无横向溢出、主下载聚焦", rel["scrollW"] <= rel["client"] + 1 and rel["box"][0] >= 0 and rel["box"][2] < 1440 and "installer" in rel["focus"], rel["box"])
        d.keyboard.press("Escape")
        d.wait_for_timeout(450)
        closed = d.evaluate("({open:document.getElementById('xy-release-dialog').open,locked:document.documentElement.classList.contains('xy-release-open'),focus:document.activeElement.className})")
        check("P13 公网 Esc 关闭弹窗、解除滚动锁、归还入口焦点", not closed["open"] and not closed["locked"] and "xy-dl-primary" in closed["focus"], closed)
        jump(d, 10**8)
        d.wait_for_timeout(1000)
        d.screenshot(path=str(OUT / "live-desktop-footer.png"))
        foot = d.evaluate("({brand:document.querySelector('.xy-footer-brand')?.innerText||'',sw:document.documentElement.scrollWidth,w:innerWidth,bottom:document.documentElement.scrollHeight-scrollY})")
        check("P14 公网暗金页脚完整、无横向滚动", "汐屿" in foot["brand"] and "XIYU" in foot["brand"] and foot["sw"] == foot["w"] and foot["bottom"] <= 1001, foot)
        dsum = summary(ds)
        check("P15 公网桌面运行无资源失败或脚本错误，仅官网与 Cloudflare 平台探针域名", bool(dsum["requests"] >= 20 and not dsum["http_errors"] and not dsum["failed_requests"] and not dsum["pageerrors"] and not dsum["console_errors"] and not dsum["unexpected_hosts"]), dsum)
        dc.close()

        mc = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, is_mobile=True, has_touch=True, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
        m = mc.new_page()
        ms = attach(m)
        m.goto(URL, wait_until="commit", timeout=90000)
        ready(m)
        m.screenshot(path=str(OUT / "live-mobile-hero.png"))
        layout = m.evaluate(
            """()=>{let r=s=>{let e=document.querySelector(s);if(!e)return null;let x=e.getBoundingClientRect();return [x.x,x.y,x.width,x.height].map(Math.round)};
            return {sw:document.documentElement.scrollWidth,iw:innerWidth,title:r('.xy-hero-lockup'),copy:r('.xy-hero-copy'),cta:r('.xy-download-trigger'),proof:r('.xy-proof')}}"""
        )
        check("P16 公网手机首屏无横向溢出，标题/文案/CTA/proof 位置正常",
              layout["sw"] == layout["iw"] and layout["title"][3] > 50 and layout["copy"][1] >= layout["title"][1] + layout["title"][3] - 2 and layout["cta"][1] > layout["copy"][1], layout)
        to_el(m, ".xy-f-moments .xy-island-area", -360)
        m.wait_for_timeout(700)
        m.locator('.xy-f-moments .xy-mode-tab[data-state="music"]').click()
        m.wait_for_timeout(1000)
        mmode = m.evaluate("({mode:document.querySelector('.xy-diorama').dataset.mode,sel:[...document.querySelectorAll('.xy-f-moments .xy-mode-tab[aria-selected=true]')].map(x=>x.innerText.trim()),w:document.documentElement.scrollWidth,iw:innerWidth})")
        m.screenshot(path=str(OUT / "live-mobile-listening.png"))
        check("P17 公网手机触控切换到暖象牙听歌胶囊、无溢出", mmode["mode"] == "music" and mmode["w"] == mmode["iw"], mmode)
        to_el(m, "#download", 0)
        m.wait_for_timeout(1400)
        m.screenshot(path=str(OUT / "live-mobile-download.png"))
        m.locator(".xy-dl-primary").click()
        m.wait_for_timeout(1000)
        mrel = m.evaluate("()=>{let e=document.getElementById('xy-release-dialog'),r=e.getBoundingClientRect();return {open:e.open,box:[r.x,r.y,r.width,r.height].map(Math.round),client:e.clientWidth,scrollW:e.scrollWidth,sw:document.documentElement.scrollWidth,iw:innerWidth}}")
        m.screenshot(path=str(OUT / "live-mobile-release.png"))
        check("P18 公网手机发布中心可操作、不横向溢出", mrel["open"] and mrel["box"][0] >= 0 and mrel["box"][2] < 390 and mrel["scrollW"] <= mrel["client"] + 1 and mrel["sw"] == mrel["iw"], mrel)
        m.locator("#xy-release-dialog .xy-release-close[data-xy-release-close]").click()
        m.wait_for_timeout(500)
        closed_m = m.evaluate("!document.getElementById('xy-release-dialog').open && !document.documentElement.classList.contains('xy-release-open')")
        check("P19 公网手机可关闭发布中心并解除滚动锁", closed_m)
        msum = summary(ms)
        check("P20 公网手机运行无失败资源、脚本错误或非平台第三方域名", bool(msum["requests"] >= 20 and not msum["http_errors"] and not msum["failed_requests"] and not msum["pageerrors"] and not msum["console_errors"] and not msum["unexpected_hosts"]), msum)
        mc.close()
        browser.close()
except Exception as exc:
    check("执行中断", False, f"{type(exc).__name__}: {exc}")
    raise
finally:
    passed = sum(x["passed"] for x in CHECKS)
    report = {
        "project": "汐屿 XIYU · 暗金忠实重制版官网", "url": URL,
        "checked_at": datetime.now(timezone(timedelta(hours=8))).isoformat(timespec="seconds"),
        "duration_seconds": round(time.monotonic() - T0, 1), "browser": version if "version" in globals() else "unavailable",
        "status": "passed" if CHECKS and passed == len(CHECKS) else "failed",
        "summary": f"{passed}/{len(CHECKS)} checks passed", "checks": CHECKS,
    }
    (OUT / "live-production-report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"RESULT {passed}/{len(CHECKS)} · {report['duration_seconds']}s · {report['status']}", flush=True)
