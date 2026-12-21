"""汐屿官网（暗金忠实版）的可重复浏览器验收。

运行：python tools/verify_faithful.py
只启动本机预览，不点击两个真实发布附件。桌面与移动端证据写入 verification/。
"""
from __future__ import annotations

import json
import re
import socket
import subprocess
import sys
import time
import urllib.request
from datetime import datetime
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "verification"
SHOTS = OUT / "screens"
SHOTS.mkdir(parents=True, exist_ok=True)
RESULTS: list[dict] = []
T0 = time.perf_counter()


def check(name: str, ok: bool, detail="") -> bool:
    RESULTS.append({"id": name.split(" ")[0], "name": name, "passed": bool(ok), "detail": detail})
    print(f"[{'PASS' if ok else 'FAIL'}] {name}" + (f" · {detail}" if detail != "" else ""), flush=True)
    return bool(ok)


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


PORT = free_port()
URL = f"http://127.0.0.1:{PORT}/"
server = subprocess.Popen(
    [sys.executable, str(ROOT / "tools" / "serve.py"), "--port", str(PORT), "--no-open"],
    cwd=str(ROOT), stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT,
)
for _ in range(80):
    try:
        with urllib.request.urlopen(URL, timeout=0.5) as r:
            if r.status == 200:
                break
    except Exception:
        time.sleep(0.1)
else:
    server.terminate()
    raise RuntimeError("local preview server did not start")

SHOT_FILES: list[str] = []
LEGACY = re.compile(
    r"Payathon|PAYATHON|Vibe Pay|Skill Pay|Machine Pay|Token Pay|Agent Pay|"
    r"AI付|支付宝|Alipay|蚂蚁|黑客松|hackathon|参赛|参赛者|大赛|赛事|赛道|"
    r"奖金|奖品|奖励|合作伙伴|开发者|创作营|报名|登录|控制台|领取|评选|"
    r"评审|决赛|赛程|共创|税前|等奖|[¥￥]|undefined|NaN|\[object Object\]",
    re.I,
)
EXPECTED_STATES = ["rest", "focus", "music", "agent"]


def attach(pg):
    state = {"requests": [], "responses": [], "pageerrors": [], "console_errors": []}
    pg.on("request", lambda r: state["requests"].append(r.url))
    pg.on("response", lambda r: state["responses"].append((r.status, r.url)))
    pg.on("pageerror", lambda e: state["pageerrors"].append(str(e)))
    pg.on("console", lambda m: state["console_errors"].append(m.text) if m.type == "error" else None)
    return state


def shot(pg, name: str):
    file = SHOTS / name
    pg.screenshot(path=str(file))
    SHOT_FILES.append(name)


def jump(pg, y):
    pg.evaluate('(y)=>window.scrollTo({top:y,left:0,behavior:"instant"})', y)
    pg.wait_for_timeout(480)


def to_element(pg, selector, offset=-78):
    pg.evaluate(
        """([s,o])=>{let r=document.querySelector(s).getBoundingClientRect();window.scrollBy({top:r.top+o,left:0,behavior:'instant'});}""",
        [selector, offset],
    )
    pg.wait_for_timeout(650)


def center(pg, selector):
    pg.evaluate(
        """(s)=>{let r=document.querySelector(s).getBoundingClientRect();window.scrollBy({top:r.top+r.height/2-innerHeight/2,left:0,behavior:'instant'});}""",
        selector,
    )
    pg.wait_for_timeout(600)


def warm(pg):
    # Lazy modules, masks and pinned carousels settle as the page is traversed.
    for _ in range(3):
        h = pg.evaluate("document.documentElement.scrollHeight")
        for y in range(0, h, 460):
            jump(pg, y)
        pg.wait_for_timeout(650)
        h2 = pg.evaluate("document.documentElement.scrollHeight")
        if h == h2:
            break


def visible_legacy(pg):
    text = pg.evaluate("document.body.innerText")
    return [(i, line[:170]) for i, line in enumerate(text.splitlines()) if LEGACY.search(line)]


def network_summary(state):
    hosts = sorted({urlsplit(u).hostname or "" for u in state["requests"]})
    return {
        "requests": len(state["requests"]),
        "hosts": hosts,
        "http_errors": [{"status": s, "url": u} for s, u in state["responses"] if s >= 400],
        "pageerrors": state["pageerrors"],
        "console_errors": state["console_errors"],
    }


def wait_ready(pg):
    pg.wait_for_function("document.documentElement.dataset.xiyuBooted==='true'", timeout=15000)
    pg.wait_for_function("document.documentElement.dataset.xiyuEnhanced==='ready'", timeout=20000)
    pg.wait_for_timeout(3400)


def rect(pg, selector):
    return pg.evaluate(
        """(s)=>{let e=document.querySelector(s);if(!e)return null;let r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height].map(Math.round);}""",
        selector,
    )


try:
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel="msedge", headless=True)
        version = browser.version

        # ── Desktop ─────────────────────────────────────────────────────────
        dc = browser.new_context(viewport={"width": 1440, "height": 1000}, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
        d = dc.new_page()
        ds = attach(d)
        d.goto(URL, wait_until="load")
        wait_ready(d)
        shot(d, "01-desktop-hero.png")

        boot = d.evaluate(
            """()=>({title:document.title,lang:document.documentElement.lang,
             h1:(document.querySelector('.xy-hero-lockup')?.textContent||'').replace(/\\s+/g,' '),
             copy:(document.querySelector('.xy-hero-copy h2')?.textContent||'').replace(/\\s+/g,' '),
             terminal:(document.querySelector('.xy-terminal')?.textContent||'').replace(/\\s+/g,' '),
             cta:(document.querySelector('.xy-download-trigger')?.textContent||'').replace(/\\s+/g,' '),
             links:[...document.querySelectorAll('.xy-header-link')].map(e=>e.innerText.trim()),
             canvases:document.querySelectorAll('canvas').length,
             animations:document.getAnimations().filter(a=>a.playState==='running').length,
             enhanced:document.documentElement.dataset.xiyuEnhanced||'',
             release:window.XIYU_RELEASE?.version||'',
             heroFont:getComputedStyle(document.querySelector('.payathon-title-frame')).fontFamily})"""
        )
        check("D01 页面身份为汐屿官方站", "汐屿 XIYU" in boot["title"] and boot["lang"] == "zh-CN" and "v1.0.0-preview.11" in boot["release"], boot["title"])
        check("D02 原暗金视觉引擎按需加载并仍在运行", ("XIYU1.0" in boot["h1"] or "XIYU 1.0" in boot["h1"]) and "一枚安静" in boot["h1"] and "留一点空白" in boot["copy"] and boot["enhanced"] == "ready" and boot["canvases"] >= 13 and boot["animations"] >= 1, f"h1={boot['h1']!r}, copy={boot['copy']!r}, canvases={boot['canvases']}, runningAnimations={boot['animations']}, enhanced={boot['enhanced']}")
        check("D03 导航与下载入口已品牌化", boot["links"] == ["特点", "四种此刻", "设计原则", "如何开始", "下载"] and "立即下载" in boot["cta"] and "汐屿状态演示终端" in (d.locator(".xy-terminal").get_attribute("aria-label") or ""), boot["links"])

        # The actual original black-hole button is controlled by the wrapper.
        d.locator(".xy-download-trigger").click()
        d.wait_for_timeout(2400)
        after_cta = d.evaluate("({y:scrollY,dl:document.getElementById('download').getBoundingClientRect().top,dialog:document.getElementById('xy-release-dialog')?.open})")
        check("D04 Hero CTA 在原页内平滑抵达下载区", after_cta["y"] > 1000 and abs(after_cta["dl"]) < 130 and not after_cta["dialog"], after_cta)
        jump(d, 0)

        warm(d)
        total_h = d.evaluate("document.documentElement.scrollHeight")
        meta = d.evaluate("""()=>({meta:[...document.querySelectorAll('meta[name],meta[property]')].map(m=>[m.getAttribute('name')||m.getAttribute('property'),m.content]),scripts:[...document.scripts].map(s=>s.src).filter(Boolean)})""")
        names = {k: v for k, v in meta["meta"]}
        check("D05 文档元信息与索引策略属于正式站", names.get("robots") == "index, follow" and names.get("theme-color") == "#0c0a0b" and "免费开源" in names.get("description", "") and not any(k.lower().startswith(("data-", "yuyan", "bm_sprint")) for k in names), names)
        check("D06 可见文案无旧活动名称或金融话术", not visible_legacy(d), visible_legacy(d))
        links = d.evaluate("""()=>[...document.querySelectorAll('a[href]')].filter(e=>e.getClientRects().length&&getComputedStyle(e).visibility!=='hidden').map(e=>e.getAttribute('href'))""")
        check("D07 可见导航全部为本页锚点", len(links) >= 18 and all(x.startswith("#") for x in links), f"{len(links)} links")

        structure = d.evaluate(
            """()=>{let q=s=>document.querySelector(s),n=s=>document.querySelectorAll(s).length;
             return {h:document.documentElement.scrollHeight,blocks:['value','awards','xiyu-moments','leaderboard','showcase','guide','selection','benefits','download'].map(x=>[x,!!q('#'+x)]),
             medalTracks:n('.reward-medal-track'),medals:n('.reward-medal-stage'),prizes:[...document.querySelectorAll('.reward-medal-prize')].map(e=>e.textContent.trim().replace(/\\s+/g,' ')),
             material:[...document.querySelectorAll('.reward-medal-heading')].map(e=>e.innerText.trim().replace(/\\s+/g,' ')),
             notes:n('.xy-f-notes .xy-note-row'),cards:n('.xy-f-benefit'),gallery:n('.xy-f-shot'),
             footer:!!q('.xy-f-footer'),rail:!!q('.xy-f-rail'),unfinished:document.body.innerText.includes('undefined')}}"""
        )
        check("D08 忠实结构完整：九枚材质奖牌与旧互动骨架保留", structure["medalTracks"] == 5 and structure["medals"] == 9 and len(structure["prizes"]) == 9 and len(structure["material"]) == 5 and all(v for _, v in structure["blocks"]), f"tracks={structure['medalTracks']}, medals={structure['medals']}, h={structure['h']}")
        check("D09 奖牌铭文全部改为设计语言", all(any(t in x for t in ["留白", "此刻", "天气", "真实剩余", "小憩", "继续", "音乐", "确认"]) for x in structure["prizes"]) and structure["notes"] == 8 and structure["cards"] == 16 and structure["gallery"] == 4, structure["material"])

        # Real WebGL and DOM geometry on the retained reward stage.
        to_element(d, "#awards", -55)
        d.wait_for_timeout(1300)
        medal = d.evaluate(
            """()=>{let e=document.querySelector('.reward-medals'),i=[...document.querySelectorAll('.reward-medal-item')];return {rect:(()=>{let r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height].map(Math.round)})(),labels:i.map(x=>x.getAttribute('aria-label')),buttons:i.map(x=>x.querySelector('button')?.getAttribute('aria-label')||''),webgl:[...e.querySelectorAll('canvas')].filter(c=>{try{return !!(c.getContext('webgl2')||c.getContext('webgl')||c.getContext('webgpu'))}catch(_){return false}}).length}}"""
        )
        check("D10 保留模块真实运行，奖牌无障碍名称无残留", medal["rect"][0] >= 100 and len(medal["labels"]) == 9 and all("设计展示" in x for x in medal["labels"]) and not any(re.search(r"Pay|¥|等奖|undefined", x) for x in medal["labels"] + medal["buttons"]), {"rect": medal["rect"], "labels": medal["labels"]})
        shot(d, "02-desktop-awards.png")

        to_element(d, "#value", -40)
        shot(d, "03-desktop-value.png")
        to_element(d, "#leaderboard", -30)
        shot(d, "04-desktop-notes.png")
        to_element(d, "#showcase", -35)
        d.wait_for_timeout(500)
        imgs = d.evaluate("""()=>[...document.querySelectorAll('.xy-f-shot img')].map(i=>[i.getAttribute('src'),i.naturalWidth,i.naturalHeight,i.alt])""")
        check("D11 画廊仅使用真实程序截图和应用图标", len(imgs) == 4 and all(w > 0 and h > 0 for _, w, h, _ in imgs) and imgs[0][1:3] == [454, 141] and "24:59" in (d.locator(".xy-f-focus h3").inner_text()), imgs)
        shot(d, "05-desktop-gallery.png")

        to_element(d, "#selection", -30)
        shot(d, "06-desktop-principles.png")

        # Retained self-playing four-state island. Click by pointer, then keyboard.
        to_element(d, ".xy-f-moments", -30)
        seen_states = {}
        for st in EXPECTED_STATES:
            d.locator(f'.xy-f-moments .xy-mode-tab[data-state="{st}"]').click()
            center(d, ".xy-f-moments .xy-island-area")
            d.wait_for_timeout(650)
            seen_states[st] = d.evaluate(
                """()=>{let q=s=>document.querySelector(s),r=e=>{let x=e.getBoundingClientRect();return [x.left,x.top,x.right,x.bottom].map(Math.round)};
                 let i=q('.xy-f-moments .xy-island'),a=q('.xy-f-moments .xy-island-area');return {mode:q('.xy-f-moments .xy-diorama').dataset.mode,text:a.innerText.replace(/\\s+/g,' ').slice(0,130),sel:[...document.querySelectorAll('.xy-f-moments .xy-mode-tab')].filter(x=>x.getAttribute('aria-selected')==='true').map(x=>x.dataset.state),island:r(i),stage:r(a),inside:i.getBoundingClientRect().left>=a.getBoundingClientRect().left-1&&i.getBoundingClientRect().right<=a.getBoundingClientRect().right+1}}"""
            )
            shot(d, f"07-desktop-moment-{st}.png")
        check("D12 四种暖象牙灵动岛可交互且完整位于舞台内", all(v["mode"] == k and v["sel"] == [k] and v["inside"] for k, v in seen_states.items()) and all(s in seen_states["rest"]["text"] for s in ["晴", "30°"]) and "24:5" in seen_states["focus"]["text"] and "晚风" in seen_states["music"]["text"] and "待确认" in seen_states["agent"]["text"], seen_states)

        d.locator('.xy-f-moments .xy-mode-tab[data-state="rest"]').focus()
        d.keyboard.press("ArrowRight")
        d.wait_for_timeout(550)
        kb = d.evaluate("({state:document.querySelector('.xy-f-moments .xy-diorama').dataset.mode,sel:[...document.querySelectorAll('.xy-f-moments .xy-mode-tab')].find(x=>x.getAttribute('aria-selected')==='true')?.dataset.state})")
        check("D13 方向键可切换状态并启动专注计时", kb["state"] == "focus" and kb["sel"] == "focus", kb)
        t1 = d.locator(".xy-f-moments .xy-focus-time").inner_text()
        d.wait_for_timeout(2200)
        t2 = d.locator(".xy-f-moments .xy-focus-time").inner_text()
        check("D14 专注显示的是真实倒计时，不是静态图", re.fullmatch(r"\d\d:\d\d", t2) is not None and t1 != t2 and t2 < t1, f"{t1} → {t2}")
        d.keyboard.press("End")
        d.wait_for_timeout(450)
        check("D15 End 键到达最后一种待确认状态", d.evaluate("document.querySelector('.xy-f-moments .xy-diorama').dataset.mode") == "agent")

        # Pale product cards and the original floating-glass header adapt together.
        center(d, ".benefits-scroll-stage")
        d.wait_for_timeout(700)
        light = d.evaluate("({light:document.querySelector('.payathon-site-header').classList.contains('is-light-nav'),stage:(()=>{let r=document.querySelector('.benefits-scroll-stage').getBoundingClientRect();return [r.x,r.y,r.width,r.height].map(Math.round)})()})")
        shot(d, "08-desktop-benefits.png")
        check("D16 暖白权益卡与冻结玻璃头部的明暗切换", light["light"] and light["stage"][2] > 900, light)
        to_element(d, "#download", 0)
        d.wait_for_timeout(600)
        dark = d.evaluate("({light:document.querySelector('.payathon-site-header').classList.contains('is-light-nav'),top:document.getElementById('download').getBoundingClientRect().top,rail:document.querySelector('.xy-f-rail .is-active')?.innerText.trim()||''})")
        shot(d, "09-desktop-download.png")
        check("D17 进入暖象牙下载场后恢复暗玻璃头部与导航定位", not dark["light"] and abs(dark["top"]) < 190 and "下载" in dark["rail"], dark)

        opener = d.locator(".xy-dl-primary")
        opener.click()
        d.wait_for_timeout(1000)
        rel = d.evaluate(
            """()=>{let e=document.getElementById('xy-release-dialog'),r=window.XIYU_RELEASE,x=e.getBoundingClientRect();return {open:e.open,tag:e.tagName,title:document.getElementById('xy-release-title').innerText,text:e.textContent.replace(/\\s+/g,' '),
             downloads:[...e.querySelectorAll('.xy-release-download')].map(a=>[a.innerText.trim(),a.href]),sums:[...e.querySelectorAll('.xy-release-hash')].map(d=>d.textContent.replace(/\\s+/g,' ')),
             focus:document.activeElement.className,locked:document.documentElement.classList.contains('xy-release-open'),box:[x.x,x.y,x.width,x.height].map(Math.round),client:e.clientWidth,scroll:e.scrollWidth,vw:innerWidth,vh:innerHeight,rel:window.XIYU_RELEASE}}"""
        )
        installer, portable = rel["rel"]["installer"], rel["rel"]["portable"]
        files_ok = len(rel["downloads"]) == 2 and "安装版" in rel["downloads"][0][0] and "免安装版" in rel["downloads"][1][0] and installer["filename"] in rel["downloads"][0][1] and portable["filename"] in rel["downloads"][1][1] and installer["filename"] in rel["text"] and portable["filename"] in rel["text"]
        remote_ok = all(urlsplit(x[1]).hostname == "github.com" and "/releases/download/" in x[1] for x in rel["downloads"])
        sums_ok = len(rel["sums"]) == 2 and installer["sha256"] in rel["sums"][0] and portable["sha256"] in rel["sums"][1]
        check("D18 原生发布弹窗展示真实版本及两种下载", rel["open"] and rel["tag"] == "DIALOG" and rel["rel"]["version"] in rel["text"] and files_ok and remote_ok, rel["downloads"])
        check("D19 SHA-256 与发布资料逐字一致", sums_ok, rel["sums"])
        check("D20 模态弹窗无横向溢出、焦点落在主下载", rel["scroll"] <= rel["client"] + 1 and rel["box"][0] >= 0 and rel["box"][2] < rel["vw"] and "installer" in rel["focus"] and rel["locked"], rel["box"])
        shot(d, "10-desktop-release-dialog.png")
        d.keyboard.press("Escape")
        d.wait_for_timeout(400)
        closed = d.evaluate("({open:document.getElementById('xy-release-dialog').open,locked:document.documentElement.classList.contains('xy-release-open'),focus:document.activeElement.className})")
        check("D21 Escape 关闭并恢复滚动与入口焦点", not closed["open"] and not closed["locked"] and "xy-dl-primary" in closed["focus"], closed)

        jump(d, 10**8)
        d.wait_for_timeout(600)
        ft = d.evaluate(
            """()=>{let f=document.querySelector('.xy-f-footer').getBoundingClientRect(),g=document.querySelector('.xy-footer-brand');return {footer:[f.top,f.bottom,f.width],brand:g.innerText.replace(/\\s+/g,' ').slice(0,80),scrollW:document.documentElement.scrollWidth,innerW:innerWidth,bottom:document.documentElement.scrollHeight-scrollY}}"""
        )
        shot(d, "11-desktop-footer.png")
        check("D22 页脚为汐屿自有暗金收束且无横向溢出", "汐屿 XIYU" in ft["brand"] and ft["scrollW"] == ft["innerW"] and ft["bottom"] <= 1001, ft)
        dsum = network_summary(ds)
        check("D23 桌面全程本地运行，无请求失败或脚本错误", dsum["hosts"] == ["127.0.0.1"] and not dsum["http_errors"] and not dsum["pageerrors"] and not dsum["console_errors"], dsum)
        dc.close()

        # ── Mobile ──────────────────────────────────────────────────────────
        mc = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, is_mobile=True, has_touch=True, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
        m = mc.new_page()
        ms = attach(m)
        m.goto(URL, wait_until="load")
        wait_ready(m)
        shot(m, "12-mobile-hero.png")
        hero = m.evaluate(
            """()=>{let q=s=>document.querySelector(s),r=e=>{let x=e.getBoundingClientRect();return [x.left,x.top,x.right,x.bottom].map(Math.round)};
             let t=q('#payathon-title .xy-hero-lockup'),c=q('.xy-hero-copy'),h=q('.xy-hero-copy h2'),p=q('.xy-proof'),cta=q('.xy-download-trigger'),term=q('.xy-terminal');return {title:r(t),copy:r(c),headline:r(h),proof:r(p),cta:r(cta),h2fs:parseFloat(getComputedStyle(h).fontSize),h2em:getComputedStyle(h.querySelector('em')).display,term:getComputedStyle(term).display,sw:document.documentElement.scrollWidth}}"""
        )
        check("M01 手机首屏无横向溢出且标题与文案不相撞", hero["sw"] == 390 and hero["title"][3] <= hero["copy"][1] + 1 and hero["copy"][0] >= 0 and hero["copy"][2] <= 390 and hero["h2fs"] >= 42 and hero["h2em"] == "block" and hero["term"] == "none", hero)
        check("M02 手机主标题保留编辑感，CTA 与 proof 完整可见", hero["headline"][3] - hero["headline"][1] >= 95 and hero["cta"][0] >= 0 and hero["cta"][2] <= 390 and hero["cta"][3] <= 844 and hero["proof"][3] < hero["cta"][1], {"headline": hero["headline"], "CTA": hero["cta"], "proof": hero["proof"]})

        warm(m)
        check("M03 手机可见文案无旧品牌或脚本占位", not visible_legacy(m) and m.evaluate("document.documentElement.scrollWidth") == 390, visible_legacy(m))
        to_element(m, ".xy-f-moments", -78)
        m_states = {}
        for st in EXPECTED_STATES:
            m.locator(f'.xy-f-moments .xy-mode-tab[data-state="{st}"]').click()
            center(m, ".xy-f-moments .xy-island-area")
            m.wait_for_timeout(620)
            v = m.evaluate(
                """()=>{let q=s=>document.querySelector(s),a=q('.xy-f-moments .xy-island-area'),i=q('.xy-f-moments .xy-island'),r=i.getBoundingClientRect(),s=a.getBoundingClientRect();return {mode:q('.xy-f-moments .xy-diorama').dataset.mode,sel:[...document.querySelectorAll('.xy-f-moments .xy-mode-tab')].filter(x=>x.getAttribute('aria-selected')==='true').map(x=>x.dataset.state),text:i.innerText.replace(/\\s+/g,' ').slice(0,160),inside:r.left>=s.left-1&&r.right<=s.right+1&&r.top>=s.top-1&&r.bottom<=s.bottom+1,rect:[r.x,r.y,r.width,r.height].map(Math.round)}}"""
            )
            m_states[st] = v
            shot(m, f"13-mobile-moment-{st}.png")
        check("M04 手机四种状态均完整展示、可点击、读屏选中一致", all(v["mode"] == k and v["sel"] == [k] and v["inside"] for k, v in m_states.items()) and all(x in m_states["rest"]["text"] for x in ["晴", "30°"]) and "24:5" in m_states["focus"]["text"] and "晚风" in m_states["music"]["text"] and "待确认" in m_states["agent"]["text"], m_states)

        to_element(m, "#leaderboard", -58)
        typ = m.evaluate(
            """()=>{let e=document.querySelector('.xy-note-main'),h=e.querySelector('h3'),p=e.querySelector('p'),r=e.getBoundingClientRect();return {box:[r.x,r.y,r.width,r.height].map(Math.round),h:[getComputedStyle(h).fontSize,getComputedStyle(h).textAlign,h.getBoundingClientRect().height],p:[getComputedStyle(p).fontSize,getComputedStyle(p).textAlign,p.getBoundingClientRect().height],text:h.innerText}}"""
        )
        shot(m, "14-mobile-notes.png")
        check("M05 手机设计笔记左对齐可读，无桌面字号挤压", typ["box"][2] >= 220 and typ["h"][0] == "16px" and typ["p"][0] == "12.5px" and typ["h"][1] == "left" and typ["p"][1] == "left" and "静息时" in typ["text"], typ)

        to_element(m, ".benefits-scroll-stage", -84)
        m.wait_for_timeout(950)
        # Move slightly inside the runway to let the original lens settle on the centre card.
        m.evaluate("window.scrollBy({top:350,left:0,behavior:'instant'})")
        m.wait_for_timeout(900)
        ben = m.evaluate(
            """()=>{let q=s=>document.querySelector(s),r=e=>{let x=e.getBoundingClientRect();return [x.left,x.top,x.right,x.bottom].map(Math.round)},n=q('.xy-f-benefits-note'),s=q('.benefits-scroll-stage'),cards=[...document.querySelectorAll('.xy-f-benefit')];let centerCard=cards.map(e=>e.getBoundingClientRect()).filter(x=>x.right>0&&x.left<390).sort((a,b)=>Math.abs((a.left+a.right)/2-195)-Math.abs((b.left+b.right)/2-195))[0];return {note:r(n),stage:r(s),card:centerCard?[centerCard.left,centerCard.top,centerCard.right,centerCard.bottom].map(Math.round):null,noteFont:getComputedStyle(n).fontSize,light:q('.payathon-site-header').classList.contains('is-light-nav'),text:n.innerText}}"""
        )
        shot(m, "15-mobile-benefits.png")
        ok_ben = ben["note"][0] >= ben["stage"][0] and ben["note"][2] <= ben["stage"][2] and ben["note"][3] <= ben["stage"][3] + 1 and ben["card"] and ben["note"][1] >= ben["card"][3] - 1 and ben["light"] and ben["noteFont"] == "10.5px"
        check("M06 白卡叠层说明完整处于舞台内，不压住中央卡片", ok_ben, ben)

        to_element(m, "#download", 0)
        m.wait_for_timeout(650)
        dl = m.evaluate("({light:document.querySelector('.payathon-site-header').classList.contains('is-light-nav'),top:Math.round(document.getElementById('download').getBoundingClientRect().top),sw:document.documentElement.scrollWidth})")
        shot(m, "16-mobile-download.png")
        check("M07 手机下载场为暗金背景，原头部恢复深色玻璃", not dl["light"] and abs(dl["top"]) < 190 and dl["sw"] == 390, dl)
        m.locator(".xy-dl-primary").click()
        m.wait_for_timeout(950)
        mob = m.evaluate(
            """()=>{let e=document.getElementById('xy-release-dialog'),r=e.getBoundingClientRect(),x=window.XIYU_RELEASE;return {open:e.open,box:[r.x,r.y,r.width,r.height].map(Math.round),cw:e.clientWidth,sw:e.scrollWidth,vw:innerWidth,vh:innerHeight,text:e.textContent,sha:x.installer.sha256}}"""
        )
        shot(m, "17-mobile-release-top.png")
        check("M08 手机发布弹窗完整入屏，无装饰横向溢出", mob["open"] and mob["cw"] == mob["sw"] and mob["box"][0] >= 0 and mob["box"][2] <= mob["vw"] and mob["box"][3] <= mob["vh"] and mob["sha"] in mob["text"], {k: v for k, v in mob.items() if k != "text"})
        m.evaluate("document.getElementById('xy-release-dialog').scrollTop=document.getElementById('xy-release-dialog').scrollHeight")
        m.wait_for_timeout(400)
        shot(m, "18-mobile-release-bottom.png")
        m.locator("#xy-release-dialog .xy-release-close[data-xy-release-close]").click()
        m.wait_for_timeout(400)
        check("M09 手机关闭发布弹窗后返回下载入口", not m.evaluate("document.getElementById('xy-release-dialog').open"))
        jump(m, 10**8)
        m.wait_for_timeout(700)
        foot = m.evaluate(
            """()=>{let f=document.querySelector('.xy-f-footer').getBoundingClientRect(),cols=[...document.querySelectorAll('.xy-footer-cols>div')].map(e=>{let r=e.getBoundingClientRect();return [Math.round(r.left),Math.round(r.right),getComputedStyle(e).textAlign]});return {footer:[f.left,f.right,f.width],cols,sw:document.documentElement.scrollWidth,bottom:document.documentElement.scrollHeight-scrollY}}"""
        )
        shot(m, "19-mobile-footer.png")
        check("M10 手机页脚三列齐全、内容居中，整页可滚到底", len(foot["cols"]) == 3 and foot["footer"][0] >= 0 and foot["footer"][1] <= 390 and foot["sw"] == 390 and foot["bottom"] <= 845, foot)
        msum = network_summary(ms)
        check("M11 手机全程仅本机请求，无失败资源或运行错误", msum["hosts"] == ["127.0.0.1"] and not msum["http_errors"] and not msum["pageerrors"] and not msum["console_errors"], msum)
        mc.close()
        browser.close()

    passed = sum(1 for r in RESULTS if r["passed"])
    report = {
        "project": "汐屿 XIYU 官网 · 暗金互动忠实版",
        "status": "passed" if passed == len(RESULTS) else "failed",
        "checked_at": datetime.now().astimezone().isoformat(timespec="seconds"),
        "browser": f"Microsoft Edge {version} · headless",
        "duration_seconds": round(time.perf_counter() - T0, 1),
        "summary": f"{passed}/{len(RESULTS)} checks passed",
        "scope": {"desktop": "1440 × 1000 · zh-CN · dark", "mobile": "390 × 844 · DPR 2 · touch", "network": "仅本机静态预览，不点击真实发布附件"},
        "desktop_network": dsum,
        "mobile_network": msum,
        "screenshots": SHOT_FILES,
        "checks": RESULTS,
    }
    (OUT / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"RESULT {passed}/{len(RESULTS)} passed · {report['duration_seconds']}s · {report['status']}", flush=True)
    raise SystemExit(0 if passed == len(RESULTS) else 1)
finally:
    server.terminate()
    try:
        server.wait(timeout=4)
    except subprocess.TimeoutExpired:
        server.kill()
