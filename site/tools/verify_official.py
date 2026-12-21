"""汐屿官网 · Payathon 底版改写版：可重复的浏览器验收。

依赖：pip install playwright pillow（仅验证使用；站点本身零依赖）
运行：python tools/verify_official.py
输出：verification/verification_report.json + verification/screens/*.png

脚本自行在随机空闲端口启动 tools/serve.py，不依赖外部网络或后台服务。
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import socket
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

from playwright.sync_api import sync_playwright

BASE = Path(__file__).resolve().parents[1]
SHOTS = BASE / "verification" / "screens"
REPORT = BASE / "verification" / "verification_report.json"


def norm(text):
    return " ".join((text or "").split())


class Audit:
    def __init__(self):
        self.items = []

    def check(self, name, passed, details):
        self.items.append({"id": name, "ok": bool(passed), "details": details})
        print(("PASS" if passed else "FAIL"), name, json.dumps(details, ensure_ascii=False), flush=True)
        return bool(passed)


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def rgb_luma(value):
    m = re.search(r"rgba?\((\d+),\s*(\d+),\s*(\d+)", value or "")
    if not m:
        return None
    r, g, b = (int(x) for x in m.groups())
    return round(0.2126 * r + 0.7152 * g + 0.0722 * b, 1)


def clock_seconds(value):
    minutes, seconds = value.strip().split(":")
    return int(minutes) * 60 + int(seconds)


def attach(page, bad, failed, errors, console_errors, hosts):
    page.on("response", lambda r: bad.append({"status": r.status, "url": r.url}) if r.status >= 400 else None)
    page.on("request", lambda r: hosts.add(r.url.split("/")[2] if "://" in r.url else ""))
    page.on("requestfailed", lambda r: failed.append({"url": r.url, "error": r.failure}))
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("console", lambda m: console_errors.append(m.text[:400]) if m.type == "error" else None)


def capture(page, name):
    path = SHOTS / name
    page.screenshot(path=str(path))
    return str(path.relative_to(BASE)).replace("\\", "/")


def scroll_to(page, selector, pause=950):
    page.evaluate("(s) => document.querySelector(s).scrollIntoView({block:'start'})", selector)
    page.wait_for_timeout(pause)


def desktop_suite(browser, url, port, audit):
    bad, failed, errors, console_errors, hosts = [], [], [], [], set()
    context = browser.new_context(viewport={"width": 1440, "height": 1000}, device_scale_factor=1, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
    page = context.new_page()
    attach(page, bad, failed, errors, console_errors, hosts)
    response = page.goto(url, wait_until="domcontentloaded")
    page.wait_for_function("document.documentElement.dataset.xiyuBooted === 'true'", timeout=15000)
    running_peak = 0
    for _ in range(10):
        page.wait_for_timeout(320)
        count = page.evaluate("document.getAnimations().filter(a => a.playState === 'running').length")
        running_peak = max(running_peak, count)
    page.wait_for_timeout(700)
    captures = []
    captures.append(capture(page, "01-desktop-hero.png"))

    title = page.title()
    audit.check("D01 · 文档身份与完成引导", response.status == 200 and title == "汐屿 · 给屏幕，留一点空白。" and page.evaluate("document.documentElement.classList.contains('xiyu-official')"), {"http": response.status, "title": title, "booted": True})

    hero = page.evaluate("""() => { const q=s=>document.querySelector(s), t=s=>q(s)?.innerText.trim(); return {
      word:t('.xy-wordmark'), tagline:t('.xy-hero-tagline'), eyebrow:t('.xy-hero-eyebrow'), h2:t('.xy-hero-copy h2'), lead:t('.xy-hero-sub'), cta:t('.xy-download-trigger'), proof:t('.xy-proof'), term:q('.xy-terminal')?.innerText||'', canvases:document.querySelectorAll('canvas').length, heroCanvas:document.querySelectorAll('.payathon-hero canvas').length, brand:getComputedStyle(q('.xy-wordmark-main')).fontFamily, h2Size:getComputedStyle(q('.xy-hero-copy h2')).fontSize }; }""")
    audit.check("D02 · 首屏 XIYU 1.0 品牌与中文主陈述", "XIYU" in hero["word"] and "1.0" in hero["word"] and "一枚安静的桌面小岛" in hero["tagline"] and "给屏幕" in hero["h2"] and "留一点空白" in hero["h2"] and "立即下载" in hero["cta"] and "WINDOWS 10 / 11" in hero["proof"], hero)
    audit.check("D03 · 复用原站动效引擎而非静态截图", hero["canvases"] >= 20 and hero["heroCanvas"] >= 1 and running_peak >= 5, {"canvas_total": hero["canvases"], "hero_canvas": hero["heroCanvas"], "running_web_animations_peak": running_peak, "intro_terminal": norm(hero["term"])})
    page.evaluate("window.__verifyHero = { canvases: document.querySelectorAll('canvas').length }")
    moved = page.wait_for_function("window.scrollY >= 0 && document.querySelector('.xy-terminal')?.innerText.includes('静息')", timeout=10000)
    term = norm(page.locator(".xy-terminal").inner_text())
    audit.check("D04 · 自写终端逐行演绎 xiyu --now", "$ xiyu --now" in term and "静息" in term, {"terminal": term})

    body = norm(page.evaluate("document.body.innerText"))
    leftovers = [x for x in ["PAYATHON", "Payathon", "立即报名", "决赛入围", "奖池", "赛事合作伙伴", "技术支持"] if x in body]
    hidden = page.evaluate("""() => Object.fromEntries(['.tide-footer','.footerScrollShell','.bubbleSupportButton','.event-contents','.ascii-section-transition'].map(s=>[s,getComputedStyle(document.querySelector(s)).display]))""")
    audit.check("D05 · 活动文案、旧页脚与旧侧栏不可见", not leftovers and all(v == "none" for v in hidden.values()) and page.locator(".xy-replaced").count() == 8, {"leftover_visible_text": leftovers, "original_layers_display": hidden, "rewritten_sections": page.locator(".xy-replaced").count()})

    # 真实点击首屏主按钮：平滑滚动至暖色下载终章。
    page.locator(".xy-download-trigger").click()
    page.wait_for_timeout(2400)
    after_cta = page.evaluate("""() => { let d=document.querySelector('#download'), r=d.getBoundingClientRect(); return {scrollY:Math.round(scrollY), downloadTop:Math.round(r.top), height:Math.round(r.height), bg:getComputedStyle(d).backgroundColor}; }""")
    audit.check("D06 · 首屏『立即下载』真实点击平滑滚动至下载终章", after_cta["scrollY"] > 2500 and -30 <= after_cta["downloadTop"] <= 200 and after_cta["height"] > 650, after_cta)
    captures.append(capture(page, "02a-desktop-download-full.png"))

    # 向上滚一点触发物化原版顶栏，验证在象牙底上切到可可色墨。
    page.evaluate("() => { let d=document.querySelector('#download').getBoundingClientRect(); window.scrollTo(0, scrollY + d.top + 210); }")
    page.wait_for_timeout(300)
    page.evaluate("window.scrollBy(0,-32)")
    page.wait_for_timeout(700)
    light = page.evaluate("""() => { let h=document.querySelector('.payathon-site-header'), b=h.querySelector('.xy-brand-cn'), r=h.getBoundingClientRect(); return {cls:h.className, y:Math.round(r.y), h:Math.round(r.height), bg:getComputedStyle(h).backgroundColor, ink:getComputedStyle(b).color, hasBackdrop:(getComputedStyle(h).backdropFilter||'').includes('blur')}; }""")
    luma = rgb_luma(light["ink"])
    audit.check("D07 · 暖色终章顶栏自动切换奶油磨砂底与深可可墨", "is-light-nav" in light["cls"] and light["y"] >= -1 and light["h"] >= 55 and "rgba(255, 246, 235" in light["bg"] and luma is not None and luma < 100 and light["hasBackdrop"], {**light, "ink_luminance": luma})
    captures.append(capture(page, "02b-desktop-download-light-header.png"))

    # 自建桌面目录：仅在滚动后出现，真实点击回到四种此刻。
    audit.check("D08 · 自建 01–07 侧目录在滚动后出现", "is-visible" in (page.locator(".xy-sidebar").get_attribute("class") or "") and page.locator(".xy-side-nav-link").count() == 7, {"links": page.locator(".xy-side-nav-link").count()})
    page.locator('.xy-side-nav-link[data-target="tracks"]').click()
    page.wait_for_timeout(1900)
    side = page.evaluate("""() => { let s=document.querySelector('.xy-side-nav-link[data-target="tracks"]'), t=document.querySelector('#tracks'), a=document.querySelector('#tracks .xy-mode-tab[aria-selected="true"]'); return {hash:location.hash, scrollY:Math.round(scrollY), tracksTop:Math.round(t.getBoundingClientRect().top), active:s.classList.contains('is-active'), selected:a?.dataset.state}; }""")
    audit.check("D09 · 侧目录点击跳转四种此刻并同步 active", side["hash"] == "#tracks" and side["scrollY"] > 1500 and side["active"] and side["selected"] == "rest", side)
    page.wait_for_timeout(600)
    captures.append(capture(page, "03-desktop-states-rest.png"))

    def state_after(kind):
        page.locator(f'.xy-mode-tab[data-state="{kind}"]').click()
        page.wait_for_timeout(650)
        return page.evaluate("""() => { let st=document.querySelector('#tracks .xy-diorama'), isl=document.querySelector('.xy-island'), r=isl.getBoundingClientRect(), selected=[...document.querySelectorAll('.xy-mode-tab[aria-selected="true"]')].map(x=>x.dataset.state), info=document.querySelector('.xy-mode-info'); return {state:st.dataset.mode, selected, cls:isl.className, title:info.querySelector('h3')?.innerText, text:info.innerText.replace(/\\s+/g,' '), islandText:isl.innerText.replace(/\\s+/g,' '), rect:[Math.round(r.x),Math.round(r.y),Math.round(r.width),Math.round(r.height)], running:document.getAnimations().filter(a=>a.playState==='running').length, focused:document.activeElement?.dataset?.state||''}; }""")

    rest = state_after("rest")
    audit.check("D10 · 四种此刻 / 静息：选中项与象牙小岛完整呈现", rest["state"] == "rest" and rest["selected"] == ["rest"] and "xy-island--rest" in rest["cls"] and rest["rect"][0] >= 0 and rest["rect"][2] > 350 and "什么都不做" in rest["text"], rest)

    focus = state_after("focus")
    page.wait_for_timeout(1500)
    timer = page.evaluate("""() => { let a=document.querySelector('.xy-focus-time'), b=document.querySelector('.xy-focus-ring > span'), ring=document.querySelector('.xy-focus-ring'); return {time:a.innerText, ringTime:b.innerText, prog:ring.style.getPropertyValue('--xy-progress'), aria:b.getAttribute('aria-live')}; }""")

    focus_seconds = clock_seconds(timer["time"])
    audit.check("D11 · 专注：真实 25 分钟倒计时与进度环在走", focus["state"] == "focus" and "xy-island--focus" in focus["cls"] and 1487 <= focus_seconds <= 1498 and timer["time"] == timer["ringTime"] and 350.0 < float(timer["prog"].replace("deg", "")) < 360.0, {**focus, "timer": timer, "seconds_left": focus_seconds})
    captures.append(capture(page, "04-desktop-state-focus.png"))

    music = state_after("music")
    music_ui = page.evaluate("""() => { let p=document.querySelector('.xy-progress > span'), r=p.getBoundingClientRect(); return {track:document.querySelector('.xy-track-name').innerText, artist:document.querySelector('.xy-track-artist').innerText, progressWidth:Math.round(r.width), controls:document.querySelector('.xy-music-controls')?.getAttribute('aria-hidden')}; }""")
    audit.check("D12 · 听歌：保留封面色彩的深梅色小岛、曲目与可信进度", music["state"] == "music" and "xy-island--music" in music["cls"] and music_ui["track"] == "晚风经过桌面" and "演绎曲目" in music_ui["artist"] and music_ui["progressWidth"] > 10 and page.locator(".xy-focus-time").count() == 0, {**music, **music_ui})
    captures.append(capture(page, "05-desktop-state-music.png"))

    agent = state_after("agent")
    audit.check("D13 · 待确认：只有需要决定的时刻亮起中央菱形并标明来源", agent["state"] == "agent" and "xy-island--agent" in agent["cls"] and "要把这份文档存为新版本吗" in agent["islandText"] and "来自「文档」" in agent["islandText"] and "需要你决定" in agent["islandText"] and page.locator(".xy-focus-time").count() == 0, agent)
    captures.append(capture(page, "06-desktop-state-agent.png"))

    # 键盘漫游：点击回到静息，ArrowRight → 专注，焦点随选项卡移动。
    page.locator('.xy-mode-tab[data-state="rest"]').click()
    page.wait_for_timeout(300)
    page.keyboard.press("ArrowRight")
    page.wait_for_timeout(500)
    kb = page.evaluate("""() => ({state:document.querySelector('#tracks .xy-diorama').dataset.mode, selected:document.querySelector('.xy-mode-tab[aria-selected="true"]')?.dataset.state, focused:document.activeElement?.dataset?.state||'', tabindexes:[...document.querySelectorAll('.xy-mode-tab')].map(e=>e.tabIndex)})""")
    audit.check("D14 · 选项卡键盘漫游 ArrowRight：静息 → 专注，roving tabindex", kb["state"] == "focus" and kb["focused"] == "focus" and kb["tabindexes"] == [-1, 0, -1, -1], kb)
    page.locator('.xy-mode-tab[data-state="rest"]').click()
    page.wait_for_timeout(350)

    scroll_to(page, "#leaderboard")
    notes = page.evaluate("""() => [...document.querySelectorAll('.xy-index-row')].map(e=>({n:e.querySelector('.xy-index-no').innerText,title:e.querySelector('h3').innerText,body:e.querySelector('p').innerText}))""")
    audit.check("D15 · 克制的地方：三条编辑式索引改写完整", len(notes) == 3 and [n["title"] for n in notes] == ["不制造假进度。", "不假装懂你。", "不替你决定。"] and "收起时不直接批准" in notes[2]["body"], notes)

    scroll_to(page, "#showcase", 1350)
    gallery = page.evaluate("""() => [...document.querySelectorAll('.xy-shot')].map(e=>{let im=e.querySelector('img');return {src:im.getAttribute('src'), natural:[im.naturalWidth,im.naturalHeight], shown:im.getBoundingClientRect().width>0, title:e.querySelector('h3').innerText};})""")
    expected_imgs = ["shot-focus.png", "shot-rest.png", "shot-settings.png", "xiyu-mark.png"]
    audit.check("D16 · 真实样子：四张官方真实素材全部解码且保持原比例", len(gallery) == 4 and all(g["natural"][0] > 0 and g["natural"][1] > 0 and g["shown"] and "/official/assets/" in g["src"] for g in gallery) and [g["src"].split("/")[-1] for g in gallery] == expected_imgs, gallery)
    captures.append(capture(page, "07-desktop-gallery.png"))

    scroll_to(page, "#guide")
    guide = [norm(x) for x in page.locator(".xy-step h3").all_inner_texts()]
    audit.check("D17 · 使用节奏：四步引导与反焦虑声明", guide == ["下载并打开。", "认识四种此刻。", "把注意力交还给屏幕。", "继续你本来在做的事。"] and "本地优先" in page.locator(".xy-steps-bottom").inner_text(), {"titles": guide})

    scroll_to(page, "#selection")
    principles = [norm(x) for x in page.locator(".xy-principle h3").all_inner_texts()]
    quote = norm(page.locator(".xy-principles-quote p").inner_text())
    audit.check("D18 · 设计原则：克制 / 真实 / 清晰 / 尊重", principles == ["克制", "真实", "清晰", "尊重"] and "把注意力，还给你" in quote and page.locator(".xy-principle").count() == 4, {"principles": principles, "quote": quote})

    scroll_to(page, "#download")
    download = page.evaluate("""() => {let d=document.querySelector('#download'), q=s=>d.querySelector(s);return {heading:q('.xy-title').innerText, lead:q('.xy-lead').innerText, bg:getComputedStyle(d).backgroundColor, links:[...q('.xy-download-actions').querySelectorAll('a')].map(a=>({text:a.innerText.replace(/\\s+/g,' ').trim(),href:a.getAttribute('href'),target:a.target,rel:a.rel})), buttons:[...q('.xy-download-actions').querySelectorAll('button')].map(b=>({text:b.innerText.replace(/\\s+/g,' ').trim(),type:b.type,controls:b.getAttribute('aria-controls'),haspopup:b.getAttribute('aria-haspopup'),release:b.hasAttribute('data-xy-release-open')})), meta:q('.xy-download-meta').innerText.replace(/\\s+/g,' '), note:q('.xy-download-note').innerText}; }""")
    audit.check("D19 · 暖色终章：免费开源 / Windows x64 / 本站获取入口", "把桌面" in download["heading"] and "留白一点" in download["heading"] and "Windows 10 / 11 x64" in download["lead"] and "免费开源" in download["lead"] and rgb_luma(download["bg"]) > 200 and len(download["links"]) == 1 and download["links"][0]["href"] == "#showcase" and len(download["buttons"]) == 1 and download["buttons"][0] == {"text": "获取汐屿 ↓", "type": "button", "controls": "xy-release-dialog", "haspopup": "dialog", "release": True} and "MIT" in download["meta"] and "当前公开预览 v1.0.0-preview.11" in download["note"] and "在本站选择版本" in download["note"] and "官方发布页" not in download["note"], download)

    scroll_to(page, ".xy-final", 1100)
    final = page.evaluate("""() => ({heading:document.querySelector('.xy-final h2').innerText, copy:[...document.querySelectorAll('.xy-final p')].map(p=>p.innerText.trim()).filter(Boolean).join(' ').replace(/\\s+/g,' '), imgs:[...document.querySelectorAll('.xy-final img')].length})""")
    audit.check("D20 · 收束 CTA 与小岛图形，不再出现赛事页尾", "给屏幕" in final["heading"] and "留一点空白" in final["heading"] and "该出现时出现" in final["copy"] and final["imgs"] == 0, final)
    captures.append(capture(page, "08-desktop-final.png"))

    scroll_to(page, ".xiyu-footer", 800)
    footer = page.evaluate("""() => {let f=document.querySelector('.xiyu-footer'), r=f.getBoundingClientRect();return {h:Math.round(r.height), text:f.innerText.replace(/\\s+/g,' ').trim(), cols:f.querySelectorAll('.xy-footer-col').length, links:[...f.querySelectorAll('a[href]')].map(a=>a.getAttribute('href')), off:document.querySelector('.tide-footer').getBoundingClientRect().height}; }""")
    audit.check("D21 · 专属官网页脚只含站内导航、版本与校验信息，旧页脚完全退出布局", footer["h"] > 150 and footer["cols"] == 3 and "给屏幕，留一点空白" in footer["text"] and "当前版本" in footer["text"] and "v1.0.0-preview.11" in footer["text"] and "MIT Open Source" in footer["text"] and footer["off"] == 0 and len(footer["links"]) > 0 and all(v.startswith("#") for v in footer["links"]) and not any(x in footer["text"] for x in ["访问官方网站", "官方下载页", "官方发布页", "xiyu.tryworld.com.cn"]), footer)

    # The local page is the final destination. Navigation, warm CTA and footer
    # stay on this origin; only the real attachments inside our own chooser go out.
    release_opener = page.locator("#download [data-xy-release-open]")
    release_opener.focus()
    page.keyboard.press("Enter")
    page.wait_for_timeout(750)
    chooser = page.evaluate("""() => {
      let d=document.querySelector('#xy-release-dialog'), r=d.getBoundingClientRect(), cs=getComputedStyle(d);
      let visible=e=>{let s=getComputedStyle(e),q=e.getBoundingClientRect();return e.checkVisibility({checkOpacity:true,checkVisibilityCSS:true})&&s.pointerEvents!=='none'&&q.width>0&&q.height>0};
      let outside=[...document.querySelectorAll('a[href]')].filter(a=>!d.contains(a)&&visible(a));
      let assets=[...d.querySelectorAll('.xy-release-download')].map(a=>({label:a.innerText.replace(/\\s+/g,' ').trim(),href:a.getAttribute('href'),target:a.target,rel:a.rel}));
      return {open:d.open,modal:d.matches(':modal'),rect:[r.left,r.top,r.right,r.bottom].map(Math.round),size:[d.clientWidth,d.scrollWidth,d.clientHeight,d.scrollHeight],bg:cs.backgroundImage,title:d.querySelector('#xy-release-title').innerText.replace(/\\s+/g,' ').trim(),assets:assets,hashes:[...d.querySelectorAll('.xy-release-hash code')].map(c=>c.textContent.trim()),checksum:(d.querySelector('.xy-release-checks').innerText.replace(/\\s+/g,' ').trim()+' '+d.querySelector('.xy-release-checks').getAttribute('href')),text:d.innerText.replace(/\\s+/g,' ').trim(),outsideCount:outside.length,outsideNonHash:outside.map(a=>a.getAttribute('href')).filter(h=>!/^#[A-Za-z0-9_-]+$/.test(h)),forbidden:['xiyu.tryworld.com.cn','访问官方网站','官方下载页','官方发布页为准'].filter(x=>document.body.innerText.includes(x)),active:document.activeElement?.className||'',lock:document.documentElement.classList.contains('xy-release-open')};
    }""")
    expected_hashes = ["eb4f44b9d66d850485ef78232647db91cdfb753c8bc93d78e701913b131f3609", "96ed45cbf5912cfdac7f50307348341bcaa28e28488dc52b37cd986c934a1473"]
    release_prefix = "/releases/download/v1.0.0-preview.11/"
    assets_ok = len(chooser["assets"]) == 2 and [a["label"] for a in chooser["assets"]] == ["下载安装版 ↓", "下载免安装版 ↓"] and all(a["href"].startswith("https://github.com/") and release_prefix in a["href"] and a["target"] == "_blank" and a["rel"] == "noopener noreferrer" for a in chooser["assets"]) and chooser["assets"][0]["href"].endswith("/Xiyu-Setup-v1.0.0-preview.11-x64.exe") and chooser["assets"][1]["href"].endswith("/Xiyu-v1.0.0-preview.11-windows-x64.zip")
    checksum_ok = "SHA256SUMS.txt" in chooser["checksum"] and chooser["checksum"].split(" ")[-1].startswith("https://github.com/") and release_prefix + "SHA256SUMS.txt" in chooser["checksum"]
    text_ok = all(x in chooser["text"] for x in ["XIYU DESKTOP", "v1.0.0-preview.11", "选一个版本", "把桌面留白一点", "Windows 10 / 11 x64", "MIT Open Source", "免费开源", "公开预览", "未签名", "安装版", "54.8 MB", "Xiyu-Setup-v1.0.0-preview.11-x64.exe", "免安装版", "59.7 MB", "Xiyu-v1.0.0-preview.11-windows-x64.zip", "GitHub Releases", "先不下载"])
    audit.check("D23 · 官网即终点：本站弹窗选择版本，所有普通导航只指向站内锚点", chooser["open"] and chooser["modal"] and chooser["lock"] and chooser["title"].replace(" ", "") == "选一个版本，把桌面留白一点。" and chooser["outsideCount"] >= 15 and chooser["outsideNonHash"] == [] and chooser["forbidden"] == [] and "radial-gradient" in chooser["bg"] and assets_ok and checksum_ok and chooser["hashes"] == expected_hashes and text_ok and chooser["rect"][0] >= 0 and chooser["rect"][1] >= 0 and chooser["rect"][2] <= 1440 and chooser["rect"][3] <= 1000 and chooser["rect"][3] - chooser["rect"][1] > 700, chooser)
    captures.append(capture(page, "09-desktop-release-dialog.png"))

    page.locator(".xy-release-hash summary").nth(1).click()
    page.wait_for_timeout(350)
    detail = page.evaluate("""() => {let d=document.querySelector('#xy-release-dialog'),h=d.querySelector('details[open] code');return {opened:d.querySelectorAll('details[open]').length,hash:h?.innerText||'',codeW:Math.round(h?.getBoundingClientRect().width||0),codeSW:h?.scrollWidth||0,clientW:d.clientWidth,scrollW:d.scrollWidth,clientH:d.clientHeight,scrollH:d.scrollHeight,active:document.activeElement?.className||''};}""")
    audit.check("D24 · 下载中心键盘优先：自动聚焦安装版、SHA-256 可展开且不产生横向溢出", detail["opened"] == 1 and detail["hash"] == expected_hashes[1] and detail["codeSW"] <= detail["codeW"] and detail["clientW"] == detail["scrollW"] and detail["scrollH"] >= detail["clientH"] and "xy-release-download--installer" in chooser["active"], detail)
    page.keyboard.press("Escape")
    page.wait_for_timeout(500)
    dismissed = page.evaluate("""() => ({open:document.querySelector('#xy-release-dialog').open,lock:document.documentElement.classList.contains('xy-release-open'),overflow:getComputedStyle(document.documentElement).overflowY,focus:document.activeElement?.className||'',controls:document.activeElement?.getAttribute('aria-controls'),scrollY:Math.round(scrollY)})""")
    audit.check("D25 · Esc 关闭下载中心，滚动锁解除，焦点回到『获取汐屿』", not dismissed["open"] and not dismissed["lock"] and dismissed["overflow"] != "hidden" and "xy-btn-primary" in dismissed["focus"] and dismissed["controls"] == "xy-release-dialog" and dismissed["scrollY"] > 500, dismissed)

    audit.check("D22 · 桌面运行时零报错、零 404、零第三方请求", not bad and not failed and not errors and not console_errors and hosts == {f"127.0.0.1:{port}"}, {"requests_hosts": sorted(hosts), "http_errors": bad, "failed_requests": failed, "page_errors": errors, "console_errors": console_errors})
    context.close()
    return captures


def mobile_suite(browser, url, port, audit):
    bad, failed, errors, console_errors, hosts = [], [], [], [], set()
    context = browser.new_context(viewport={"width": 390, "height": 844}, device_scale_factor=2, is_mobile=True, has_touch=True, locale="zh-CN", timezone_id="Asia/Shanghai", color_scheme="dark")
    page = context.new_page()
    attach(page, bad, failed, errors, console_errors, hosts)
    response = page.goto(url, wait_until="domcontentloaded")
    page.wait_for_function("document.documentElement.dataset.xiyuBooted === 'true'", timeout=15000)
    page.wait_for_timeout(4000)
    captures = []
    captures.append(capture(page, "mobile-01-hero.png"))
    initial = page.evaluate("""() => { let rr=s=>{let r=document.querySelector(s).getBoundingClientRect();return {l:Math.round(r.left),t:Math.round(r.top),r:Math.round(r.right),b:Math.round(r.bottom),w:Math.round(r.width),h:Math.round(r.height)}}; return {innerWidth, client:document.documentElement.clientWidth, scrollWidth:document.documentElement.scrollWidth, scrollHeight:document.documentElement.scrollHeight, title:document.title, word:rr('.xy-hero-lockup'), eyebrow:rr('.xy-hero-eyebrow'), h2:rr('.xy-hero-copy h2'), sub:rr('.xy-hero-sub'), proof:rr('.xy-proof'), cta:rr('.xy-download-trigger'), header:rr('.payathon-site-header'), toggle:rr('.siteMenuToggle'), canvas:document.querySelectorAll('canvas').length}; }""")
    no_overlap = initial["word"]["b"] <= initial["eyebrow"]["t"] and initial["eyebrow"]["b"] <= initial["h2"]["t"] and initial["h2"]["b"] <= initial["sub"]["t"] and initial["sub"]["b"] <= initial["proof"]["t"] and initial["proof"]["b"] <= initial["cta"]["t"]
    within = all(initial[k]["l"] >= -1 and initial[k]["r"] <= 391 and initial[k]["w"] > 0 and initial[k]["h"] > 0 for k in ["word", "eyebrow", "h2", "sub", "proof", "cta"])
    audit.check("M01 · 390px 首屏无横向溢出、标题到 CTA 全部可见且互不相叠", response.status == 200 and initial["innerWidth"] == 390 and initial["client"] == 390 and initial["scrollWidth"] == 390 and no_overlap and within and initial["cta"]["b"] <= 844 and initial["title"] == "汐屿 · 给屏幕，留一点空白。", initial)

    toggle = page.locator(".payathon-site-header .siteMenuToggle")
    toggle.click()
    page.wait_for_timeout(650)
    opened = page.evaluate("""() => {let t=document.querySelector('.siteMenuToggle'), m=document.querySelector('.siteMenuLinks'), r=m.getBoundingClientRect(), c=getComputedStyle(m);return {expanded:t.getAttribute('aria-expanded'), links:[...m.querySelectorAll('.xy-header-link')].map(a=>a.innerText), visible:c.visibility!=='hidden'&&c.display!=='none'&&Number(c.opacity)>0&&r.height>40, rect:[Math.round(r.x),Math.round(r.y),Math.round(r.width),Math.round(r.height)]}; }""")
    audit.check("M02 · 移动端汉堡菜单真实展开并列出五个汐屿导航入口", opened["expanded"] == "true" and opened["visible"] and opened["links"] == ["四种此刻", "真实样子", "使用节奏", "设计原则", "下载"] and opened["rect"][0] >= 0 and opened["rect"][0] + opened["rect"][2] <= 390, opened)
    captures.append(capture(page, "mobile-02-menu.png"))
    page.locator('.siteMenuLinks a[href="#tracks"]').click()
    page.wait_for_timeout(2100)
    closed = page.evaluate("""() => ({expanded:document.querySelector('.payathon-site-header .siteMenuToggle').getAttribute('aria-expanded'), hash:location.hash, scrollY:Math.round(scrollY), state:document.querySelector('#tracks .xy-diorama').dataset.mode})""")
    audit.check("M03 · 点选菜单『四种此刻』后菜单收起并滚动到状态舞台", closed["expanded"] == "false" and closed["hash"] == "#tracks" and closed["scrollY"] > 1000 and closed["state"] == "rest", closed)

    mode_results = {}
    for kind, shot in [("rest", "mobile-03-state-rest.png"), ("focus", "mobile-04-state-focus.png"), ("music", "mobile-05-state-music.png"), ("agent", "mobile-06-state-agent.png")]:
        tab = page.locator(f'.xy-mode-tab[data-state="{kind}"]')
        tab.click()
        page.wait_for_timeout(950)
        # 将整块桌面舞台滚到视口中央，便于逐态查看和取证；不改变 DOM 或交互状态。
        page.evaluate("() => { let r=document.querySelector('.xy-island-area').getBoundingClientRect(); window.scrollBy(0, r.top + r.height/2 - innerHeight/2); }")
        page.wait_for_timeout(320)
        info = page.evaluate("""() => { let isl=document.querySelector('.xy-island'), r=isl.getBoundingClientRect(), area=document.querySelector('.xy-island-area').getBoundingClientRect(); return {state:document.querySelector('#tracks .xy-diorama').dataset.mode, selected:[...document.querySelectorAll('.xy-mode-tab[aria-selected="true"]')].map(x=>x.dataset.state), cls:isl.className, rect:[Math.round(r.left),Math.round(r.top),Math.round(r.right),Math.round(r.bottom)], area:[Math.round(area.left),Math.round(area.top),Math.round(area.right),Math.round(area.bottom)], text:isl.innerText.replace(/\\s+/g,' ').trim(), overflow:document.documentElement.scrollWidth-document.documentElement.clientWidth}; }""")
        mode_results[kind] = info
        a, r = info["area"], info["rect"]
        audit.check(f"M04-{kind} · 移动端 {kind} 状态可点击切换，小岛在舞台与视口内完整显示", info["state"] == kind and info["selected"] == [kind] and info["overflow"] == 0 and r[0] >= max(0, a[0]) - 1 and r[2] <= min(390, a[2]) + 1 and r[1] >= -1 and r[3] <= 845 and len(info["text"]) > 4, info)
        if kind == "focus":
            # 小岛 aria-label 先于子文本；从时间节点读取更可靠。
            t = page.locator(".xy-focus-time").inner_text()
            audit.check("M05 · 移动端专注计时真实走动", 1 <= clock_seconds(t) <= 1500, {"time": t})
        captures.append(capture(page, shot))

    scroll_to(page, "#showcase", 1300)
    gimgs = page.evaluate("""() => [...document.querySelectorAll('.xy-shot img')].map(im=>({src:im.getAttribute('src').split('/').pop(), w:im.naturalWidth, h:im.naturalHeight, shown:im.getBoundingClientRect().width>0, cw:Math.round(im.getBoundingClientRect().width)}))""")
    audit.check("M06 · 移动端真实截图卡片懒加载后全部解码", len(gimgs) == 4 and all(g["w"] > 0 and g["shown"] for g in gimgs), gimgs)

    page.evaluate("() => { let d=document.querySelector('#download').getBoundingClientRect(); window.scrollTo(0, scrollY+d.top+210); }")
    page.wait_for_timeout(350)
    page.evaluate("window.scrollBy(0,-32)")
    page.wait_for_timeout(750)
    light = page.evaluate("""() => { let h=document.querySelector('.payathon-site-header'), b=h.querySelector('.xy-brand-cn'), r=h.getBoundingClientRect(); return {cls:h.className, y:Math.round(r.y), h:Math.round(r.height), bg:getComputedStyle(h).backgroundColor, ink:getComputedStyle(b).color, backdrop:(getComputedStyle(h).backdropFilter||'').includes('blur'), overflow:document.documentElement.scrollWidth-document.documentElement.clientWidth}; }""")
    luma = rgb_luma(light["ink"])
    audit.check("M07 · 移动端暖色下载区上滑：奶油磨砂顶栏与深色品牌清晰可读", "is-light-nav" in light["cls"] and light["y"] >= -1 and light["h"] >= 55 and "rgba(255, 246, 235" in light["bg"] and luma is not None and luma < 100 and light["backdrop"] and light["overflow"] == 0, {**light, "ink_luminance": luma})
    captures.append(capture(page, "mobile-07-download-light-header.png"))

    scroll_to(page, ".xiyu-footer", 800)
    footer = page.evaluate("""() => {let f=document.querySelector('.xiyu-footer'),r=f.getBoundingClientRect(),cols=[...f.querySelectorAll('.xy-footer-col')]; return {visible:r.height>150, cols:cols.length, align:cols.map(c=>getComputedStyle(c).textAlign), last:[cols[cols.length-1].getBoundingClientRect().left,cols[cols.length-1].getBoundingClientRect().right], overflow:document.documentElement.scrollWidth-document.documentElement.clientWidth, text:f.innerText.replace(/\\s+/g,' ').trim()}; }""")
    audit.check("M08 · 移动端专属页脚完整、对称居中且无溢出", footer["visible"] and footer["cols"] == 3 and all(a == "center" for a in footer["align"]) and footer["overflow"] == 0 and "给屏幕，留一点空白" in footer["text"] and "MIT" in footer["text"], footer)
    captures.append(capture(page, "mobile-08-footer.png"))

    mobile_release = page.locator("#download [data-xy-release-open]")
    mobile_release.scroll_into_view_if_needed()
    page.wait_for_timeout(850)
    mobile_release.tap()
    page.wait_for_timeout(850)
    mchooser = page.evaluate("""() => {
      let d=document.querySelector('#xy-release-dialog'),r=d.getBoundingClientRect(),t=d.querySelector('#xy-release-title').getBoundingClientRect();
      return {open:d.open,modal:d.matches(':modal'),lock:document.documentElement.classList.contains('xy-release-open'),rect:[r.left,r.top,r.right,r.bottom].map(Math.round),client:[d.clientWidth,d.scrollWidth,d.clientHeight,d.scrollHeight],active:document.activeElement?.className||'',assets:d.querySelectorAll('.xy-release-download').length,titleInside:t.left>=r.left&&t.right<=r.right,cardRects:[...d.querySelectorAll('.xy-release-card')].map(c=>{let x=c.getBoundingClientRect();return [Math.round(x.left),Math.round(x.right),Math.round(x.width)]}),docOverflow:document.documentElement.scrollWidth-document.documentElement.clientWidth};
    }""")
    captures.append(capture(page, "mobile-09-release-dialog-top.png"))
    page.evaluate("() => {let d=document.querySelector('#xy-release-dialog');d.scrollTo(0,d.scrollHeight);}")
    page.wait_for_timeout(500)
    mend = page.evaluate("""() => {let d=document.querySelector('#xy-release-dialog');let box=e=>{let r=e.getBoundingClientRect();return [r.left,r.top,r.right,r.bottom].map(Math.round)};return {top:Math.round(d.scrollTop),max:d.scrollHeight-d.clientHeight,portable:box(d.querySelector('.xy-release-download--portable')),back:box(d.querySelector('.xy-release-return')),dialog:box(d)};}""")
    captures.append(capture(page, "mobile-10-release-dialog-bottom.png"))
    pbox = mend["portable"]; bbox = mend["back"]; dbox = mend["dialog"]
    inside_dialog = lambda b, outer, tol=1: b[0] >= outer[0] - tol and b[2] <= outer[2] + tol and b[1] >= outer[1] - tol and b[3] <= outer[3] + tol
    audit.check("M10 · 390px 站内下载中心：真实附件可选择、横向零溢出、底部可滚动触达", mchooser["open"] and mchooser["modal"] and mchooser["lock"] and mchooser["assets"] == 2 and "xy-release-download--installer" in mchooser["active"] and mchooser["titleInside"] and mchooser["docOverflow"] == 0 and mchooser["client"][0] == mchooser["client"][1] and mchooser["rect"][0] >= 0 and mchooser["rect"][1] >= 0 and mchooser["rect"][2] <= 390 and mchooser["rect"][3] <= 844 and mchooser["rect"][2] - mchooser["rect"][0] > 340 and len(mchooser["cardRects"]) == 2 and all(c[0] >= mchooser["rect"][0] and c[1] <= mchooser["rect"][2] for c in mchooser["cardRects"]) and mend["top"] > 0 and mend["top"] == mend["max"] and inside_dialog(pbox, dbox) and inside_dialog(bbox, dbox), {"opening": mchooser, "scrolled": mend})
    page.locator(".xy-release-return").tap()
    page.wait_for_timeout(450)
    mclosed = page.evaluate("""() => ({open:document.querySelector('#xy-release-dialog').open,lock:document.documentElement.classList.contains('xy-release-open'),focus:document.activeElement?.className||'',controls:document.activeElement?.getAttribute('aria-controls')})""")
    audit.check("M11 · 移动端点按『先不下载』关闭本页弹窗并归还焦点", not mclosed["open"] and not mclosed["lock"] and "xy-btn-primary" in mclosed["focus"] and mclosed["controls"] == "xy-release-dialog", mclosed)

    audit.check("M09 · 移动端运行时零报错、零 404、零第三方请求", not bad and not failed and not errors and not console_errors and hosts == {f"127.0.0.1:{port}"}, {"request_hosts": sorted(hosts), "http_errors": bad, "failed_requests": failed, "page_errors": errors, "console_errors": console_errors})
    context.close()
    return captures


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--url", default="", help="已启动的本地 URL；省略则自行启动临时预览服务")
    args = parser.parse_args()
    SHOTS.mkdir(parents=True, exist_ok=True)
    server = None
    port = None
    if args.url:
        url = args.url
        port = int(re.search(r":(\d+)", url).group(1))
    else:
        port = free_port()
        url = f"http://127.0.0.1:{port}/"
        env = dict(os.environ, PYTHONIOENCODING="utf-8")
        server = subprocess.Popen([sys.executable, str(BASE / "tools" / "serve.py"), "--port", str(port), "--no-open"], cwd=str(BASE), stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT, env=env)
        for _ in range(50):
            try:
                with urllib.request.urlopen(url, timeout=0.5) as resp:
                    if resp.status == 200:
                        break
            except Exception:
                time.sleep(0.12)
        else:
            server.terminate()
            raise SystemExit("preview server did not start")

    started = time.time()
    audit = Audit()
    try:
        with sync_playwright() as p:
            browser = p.chromium.launch(channel="msedge", headless=True, args=["--hide-scrollbars"])
            desktop = desktop_suite(browser, url, port, audit)
            mobile = mobile_suite(browser, url, port, audit)
            version = browser.version
            browser.close()
    finally:
        if server is not None:
            server.terminate()
            try:
                server.wait(timeout=3)
            except Exception:
                server.kill()

    items = audit.items
    passed = sum(1 for x in items if x["ok"])
    report = {
        "project": "汐屿官网 · Payathon 逆向底版低改动改写",
        "status": "passed" if passed == len(items) else "failed",
        "checks_passed": passed,
        "checks_total": len(items),
        "elapsed_s": round(time.time() - started, 1),
        "run_at": dt.datetime.now().astimezone().isoformat(timespec="seconds"),
        "browser": version,
        "url": "http://127.0.0.1:8792/",
        "checks": items,
        "screenshots": desktop + mobile,
        "scope_note": "四种状态为官网交互演绎，音乐无音频、天气为示意。普通导航与页脚只在本页锚点间移动；『获取汐屿』打开本站的下载中心，只有在用户选择安装版、免安装版或校验清单时，才直达汐屿 GitHub Releases 的真实附件。验收不点击附件下载、不访问旧官网，也不在本地伪造安装包。",
    }
    REPORT.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"\nRESULT {passed}/{len(items)} {report['status']} in {report['elapsed_s']}s -> {REPORT.relative_to(BASE)}")
    if passed != len(items):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
