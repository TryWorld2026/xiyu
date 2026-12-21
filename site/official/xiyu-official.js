/* 汐屿官网 · 品牌改写层
 * Loaded after the reverse-engineered page modules.
 * The original hero engine, ASCII field, black-hole interaction, glass header
 * and scroll-driven motion keep running. Only event-specific content is
 * rewritten here — nothing in the original Payathon snapshot is overwritten.
 */
(function () {
  "use strict";

  /* This site is the official home. Navigation never leaves for a legacy site;
     the only external destinations are the genuine release attachments opened
     from our own download dialog. release-data.js is generated from upstream. */
  const RELEASE = window.XIYU_RELEASE || null;
  const RELEASE_VERSION = RELEASE ? RELEASE.version : "v1.0.0-preview.11";
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  const lockup = (extraClass) =>
    '<span class="xy-brand-lockup ' + (extraClass || "") + '" aria-label="汐屿 XIYU">' +
      '<span class="xy-brand-isle" aria-hidden="true"></span>' +
      '<span class="xy-brand-cn">汐屿</span>' +
      '<span class="xy-brand-en" aria-hidden="true">XIYU</span>' +
    "</span>";

  function setMeta(attr, key, value) {
    let el = document.head.querySelector('meta[' + attr + '="' + key + '"]');
    if (!el) {
      el = document.createElement("meta");
      el.setAttribute(attr, key);
      document.head.appendChild(el);
    }
    el.setAttribute("content", value);
  }

  /* ───────────────────────── document / head ───────────────────────── */
  function patchDocument() {
    document.documentElement.classList.add("xiyu-official");
    document.body.classList.add("xiyu-official");
    document.documentElement.lang = "zh-CN";
    document.documentElement.dataset.themeLock = "dark";
    document.documentElement.dataset.xiyuBrand = "official";
    document.documentElement.style.setProperty("--payathon-accent", "#ffb18d");
    document.documentElement.dataset.payathonPalette = "9";
    document.title = "汐屿 · 给屏幕，留一点空白。";
    setMeta("name", "description", "汐屿是一款安静的 Windows 桌面小岛。专注、音乐、天气与待确认的事，在你需要时出现；其余时候，退到屏幕顶端。免费开源，支持 Windows 10 / 11 x64。");
    setMeta("name", "theme-color", "#0b0a09");
    setMeta("property", "og:title", "汐屿 · 给屏幕，留一点空白。");
    setMeta("property", "og:description", "一枚住在 Windows 桌面顶端的安静小岛。该出现时出现，该安静时安静。");
    setMeta("property", "og:type", "website");
    const icon = document.querySelector('link[rel="icon"]');
    if (icon) icon.setAttribute("href", "/official/assets/xiyu-mark.png");
  }

  /* ───────────────────────────── header ────────────────────────────── */
  function patchHeader() {
    const brand = document.querySelector(".siteMenuBrand .brand");
    if (brand) {
      brand.innerHTML = lockup("");
      brand.setAttribute("href", "#top");
      brand.setAttribute("aria-label", "汐屿首页");
    }
    const badge = document.querySelector(".siteMenuAgentBadge");
    if (badge) badge.setAttribute("aria-hidden", "true");
    const links = document.querySelector(".siteMenuLinks");
    if (links && !links.dataset.xiyuPatched) {
      links.dataset.xiyuPatched = "true";
      links.innerHTML = [
        ["四种此刻", "#tracks"],
        ["真实样子", "#showcase"],
        ["使用节奏", "#guide"],
        ["设计原则", "#selection"],
        ["下载", "#download"]
      ].map(([label, href]) => '<a class="xy-header-link" href="' + href + '">' + label + "</a>").join("");
    }
    const actions = document.querySelector(".navActions");
    if (actions && !actions.dataset.xiyuPatched) {
      actions.dataset.xiyuPatched = "true";
      actions.innerHTML = '<a class="navButton navButtonDark xy-nav-download" href="#download"><span>免费下载</span><i class="xy-nav-arrow" aria-hidden="true">→</i></a>';
    }
    if (!document.querySelector(".xy-sidebar")) {
      const side = document.createElement("aside");
      side.className = "xy-sidebar";
      side.setAttribute("aria-label", "汐屿官网页面导航");
      side.innerHTML =
        '<div class="xy-sidebar-brand"><span class="xy-brand-isle" aria-hidden="true"></span><strong>汐屿</strong><span class="xy-sidebar-ver">v1.0</span></div>' +
        '<nav>' +
          [["01", "三种分寸", "#value"], ["02", "四种此刻", "#tracks"], ["03", "克制的地方", "#leaderboard"], ["04", "真实画面", "#showcase"], ["05", "使用节奏", "#guide"], ["06", "设计原则", "#selection"], ["07", "下载汐屿", "#download"]]
            .map(([no, label, href]) => '<a class="xy-side-nav-link" href="' + href + '" data-target="' + href.slice(1) + '"><i>' + no + "</i><span>" + label + "</span></a>").join("") +
        "</nav>";
      document.body.appendChild(side);
    }
  }

  /* ────────────────────────────── hero ─────────────────────────────── */
  function glyphs(text) {
    return Array.from(text).map((ch) => '<span class="interactive-glyph">' + (ch === " " ? "&nbsp;" : ch) + "</span>").join("");
  }

  function patchHero() {
    const frame = document.querySelector(".payathon-title-frame");
    if (frame && !frame.querySelector(".xy-hero-lockup")) {
      const lock = document.createElement("div");
      lock.className = "xy-hero-lockup";
      lock.setAttribute("role", "heading");
      lock.setAttribute("aria-level", "1");
      lock.setAttribute("aria-label", "XIYU 1.0 · 给屏幕，留一点空白");
      lock.innerHTML =
        '<div class="xy-wordmark" aria-hidden="true"><span class="xy-wordmark-main">XIYU</span><span class="xy-wordmark-edition">1.0</span></div>' +
        '<p class="xy-hero-tagline">一枚安静的桌面小岛</p>';
      frame.insertBefore(lock, frame.firstChild);
    }
    const title = document.getElementById("payathon-title");
    if (title) title.setAttribute("aria-label", "XIYU 1.0 · 给屏幕，留一点空白");
    const overview = document.querySelector(".payathon-overview");
    if (overview && !overview.querySelector(".xy-hero-copy")) {
      const copy = document.createElement("div");
      copy.className = "xy-hero-copy";
      copy.innerHTML =
        '<p class="xy-hero-eyebrow"><span></span>A QUIET ISLAND FOR YOUR DESKTOP<span></span></p>' +
        '<h2>给屏幕，<em>留一点空白。</em></h2>' +
        '<p class="xy-hero-sub">一枚住在 Windows 桌面顶端的安静小岛。<span>专注、音乐、天气与待确认的事，在该出现时出现。</span></p>';
      overview.appendChild(copy);
    }

    const start = document.querySelector(".overview-slogan-start .reveal-ink");
    const end = document.querySelector(".overview-slogan-end .reveal-ink");
    if (start && !start.dataset.xiyuPatched) {
      start.dataset.xiyuPatched = "true";
      start.innerHTML = glyphs("给屏幕");
    }
    if (end && !end.dataset.xiyuPatched) {
      end.dataset.xiyuPatched = "true";
      end.innerHTML = glyphs("留一点空白");
    }
    const desc = document.querySelector(".overview-description .reveal-ink");
    if (desc && !desc.dataset.xiyuPatched) {
      desc.dataset.xiyuPatched = "true";
      desc.innerHTML = glyphs("给屏幕，留一点空白。") + "<br>" + glyphs("该出现时出现，该安静时安静。");
    }
    const oldButton = document.querySelector(".blackhole-button");
    if (oldButton && !oldButton.classList.contains("xy-download-trigger")) {
      const button = oldButton.cloneNode(true);
      button.classList.add("xy-download-trigger");
      button.removeAttribute("data-registration-open");
      button.removeAttribute("data-typing-entry");
      button.removeAttribute("aria-haspopup");
      button.removeAttribute("aria-controls");
      button.setAttribute("aria-label", "立即下载汐屿，查看下载方式");
      button.innerHTML = '<span>立即下载</span><i class="xy-nav-cursor" aria-hidden="true">↘</i>';
      button.addEventListener("click", () => {
        const target = document.getElementById("download");
        if (target) target.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
      });
      oldButton.replaceWith(button);
    }

    const oldTerm = document.querySelector("[data-hero-terminal]");
    if (oldTerm && !document.querySelector(".xy-terminal")) {
      const term = oldTerm.cloneNode(true);
      term.classList.add("xy-terminal");
      term.removeAttribute("data-hero-terminal");
      term.setAttribute("aria-label", "汐屿状态演示终端");
      term.innerHTML = '<div class="terminal-output" aria-live="off"></div>';
      const output = term.firstElementChild;
      oldTerm.style.display = "none";
      oldTerm.removeAttribute("data-hero-terminal");
      oldTerm.setAttribute("aria-hidden", "true");
      oldTerm.parentNode.insertBefore(term, oldTerm);
      const lines = [
        ['$ xiyu --now', "terminal-line terminal-accent"],
        ['<span class="xy-term-comment">// 给屏幕，留一点空白。</span>', "terminal-line"],
        ['island.status <span class="xy-term-key">=</span> <span class="xy-term-ok">"静息"</span>;', "terminal-line"],
        ['<span class="xy-term-comment">// 该出现时出现，该安静时安静。</span>', "terminal-line"]
      ];
      if (reduced) {
        output.innerHTML = lines.map(([html, cls]) => '<div class="' + cls + '">' + html + "</div>").join("") + '<div class="terminal-line"><span class="terminal-cursor" aria-hidden="true">▌</span></div>';
      } else {
        lines.forEach(([html, cls], index) => {
          window.setTimeout(() => {
            const row = document.createElement("div");
            row.className = cls;
            row.innerHTML = html;
            output.appendChild(row);
            if (index === lines.length - 1) {
              const cursor = document.createElement("div");
              cursor.className = "terminal-line";
              cursor.innerHTML = '<span class="terminal-cursor" aria-hidden="true">▌</span>';
              output.appendChild(cursor);
            }
          }, 2000 + index * 430);
        });
      }
    }

    const proof = document.querySelector(".overview-registration");
    if (proof && !proof.classList.contains("xy-proof")) {
      proof.classList.add("xy-proof");
      proof.removeAttribute("data-overview-reveal");
      proof.removeAttribute("style");
      proof.innerHTML =
        '<span class="xy-proof-pill"><i aria-hidden="true"></i>WINDOWS 10 / 11 · x64</span>' +
        '<span class="xy-proof-small">免费开源 <b>·</b> 本地优先 <b>·</b> MIT 许可</span>';
    }
  }

  /* ─────────────────────────── shared builders ──────────────────────── */
  function putSection(selector, options) {
    const section = document.querySelector(selector);
    if (!section) return null;
    if (options.id) section.id = options.id;
    section.classList.add("xy-replaced");
    (options.classes || []).forEach((name) => section.classList.add(name));
    section.setAttribute("aria-label", options.label);
    let stage = section.querySelector(":scope > .xy-stage");
    if (!stage) {
      stage = document.createElement("div");
      stage.className = "xy-stage";
      section.appendChild(stage);
    }
    stage.innerHTML = options.html;
    return section;
  }

  function headerBlock(kicker, title, lead, extra) {
    return '<div class="xy-head-split">' +
      '<div><div class="xy-kicker">' + kicker + '</div><h2 class="xy-title">' + title + '</h2></div>' +
      '<div>' + (lead ? '<p class="xy-lead">' + lead + '</p>' : "") + (extra || "") + '</div>' +
    "</div>";
  }

  /* ─────────────────────── 00 · rhythm word ribbon ──────────────────── */
  function buildTicker() {
    const words = [
      ["静息", "REST"], ["专注", "FOCUS"], ["听歌", "MUSIC"], ["待确认", "JUST IN TIME"],
      ["Windows 10 / 11 x64", "DESKTOP"], ["免费开源", "MIT"], ["本地优先", "LOCAL FIRST"]
    ];
    const set = words.map(([cn, en]) => '<span class="xy-ribbon-item"><span class="xy-ribbon-star">✦</span>' + cn + "<small>" + en + "</small></span>").join("");
    const html =
      '<div class="xy-ticker-top"><i aria-hidden="true"></i><span>一枚住在 WINDOWS 桌面顶端的安静小岛</span><i aria-hidden="true"></i></div>' +
      '<div class="xy-ribbon" aria-label="静息、专注、听歌、待确认、Windows 10 与 11 x64、免费开源、本地优先">' +
        '<div class="xy-ribbon-track"><div class="xy-ribbon-set">' + set + '</div><div class="xy-ribbon-set" aria-hidden="true">' + set + "</div></div>" +
      "</div>";
    putSection("#race-partners", { classes: ["xy-ticker"], label: "汐屿关键词", html: html });
  }

  /* ──────────────────── 01 · original three-column value ─────────────── */
  function patchValue() {
    const section = document.getElementById("value");
    if (!section) return;
    section.classList.add("xy-value");
    const title = section.querySelector("h2");
    if (title) title.textContent = "它不抢镜。它只是，刚刚好在。";
    const items = [
      ["先退后。", "不打扰，是它理解的第一件事。<br>把安静，还给屏幕。"],
      ["再靠近。", "需要时，它才出现。<br>专注、音乐、天气与待办，都在恰当的时机。"],
      ["把选择留给你。", "信息可以出现，但决定始终属于你。<br>真正需要确认时，才轻轻提醒。"]
    ];
    section.querySelectorAll(".benefit-grid article").forEach((article, i) => {
      const h = article.querySelector("h3"), p = article.querySelector("p");
      if (h && items[i]) h.textContent = items[i][0];
      if (p && items[i]) p.innerHTML = items[i][1];
    });
  }

  /* ───────────────────── 02 · four states interactive stage ─────────── */
  const states = [
    {
      id: "rest", tab: "静息", en: "REST", no: "01", title: "静息", enLong: "REST · 什么都不做，也很好",
      quote: "什么事都没有，它最好看。",
      facts: ["一枚暖象牙色的小岛，安静地停在屏幕顶端。", "只留时间、日期与天气。不闪，不吵，也不催。"],
      foot: "DEFAULT · WARM IVORY"
    },
    {
      id: "focus", tab: "专注", en: "FOCUS", no: "02", title: "专注", enLong: "FOCUS · 真实，比漂亮重要",
      quote: "二十五分钟，可以很小，也可以很完整。",
      facts: ["预设 1、25、45 分钟；一条细线在底部轻轻亮着。", "只显示真实剩余时间。暂停、继续或休息，都由你。"],
      foot: "25:00 · TRUE REMAINING"
    },
    {
      id: "music", tab: "听歌", en: "MUSIC", no: "03", title: "听歌", enLong: "MUSIC · 一个很小的舞台",
      quote: "给旋律，一个很小的舞台。",
      facts: ["保留真实封面的颜色，让小岛跟着歌曲改变。", "沿底部显示可信进度；没有可靠时长，就不画百分比。"],
      foot: "REAL COVER · HONEST PROGRESS"
    },
    {
      id: "agent", tab: "待确认", en: "ASK", no: "04", title: "待确认", enLong: "JUST IN TIME · 选择始终在你",
      quote: "要你决定的事，才值得打断你。",
      facts: ["只在真正需要你决定时，中央的菱形才亮起。", "标清消息来自哪里。收起时不直接批准，选择始终在你。"],
      foot: "JUST-IN-TIME · YOU DECIDE"
    }
  ];

  function islandMarkup(id) {
    if (id === "rest") {
      return '<div class="xy-island xy-island--rest" role="img" aria-label="静息状态示意：暖象牙小岛显示时间和天气">' +
        '<div class="xy-rest-face"><span class="xy-rest-time">12:39</span><span class="xy-rest-rule"></span><span class="xy-rest-weather"><i class="xy-weather-dot" aria-hidden="true"></i>晴 · 30°</span><span class="xy-rest-rule"></span><span class="xy-rest-date">12月21日 · 周一</span></div></div>';
    }
    if (id === "focus") {
      return '<div class="xy-island xy-island--focus" role="img" aria-label="专注状态示意：真实倒计时二十五分钟、底部细线与暂停休息按钮">' +
        '<div class="xy-focus-face"><div class="xy-focus-ring" style="--xy-progress:360deg"><span>25:00</span></div>' +
        '<div class="xy-focus-center"><div class="xy-focus-label"><i aria-hidden="true"></i>专注</div><div class="xy-focus-time" aria-live="off">25:00</div><div class="xy-focus-caption">只记录真实流逝的时间</div><div class="xy-focus-dots" aria-hidden="true"><i></i><i></i><i></i><i></i><i class="is-on"></i><i></i><i></i><i></i><i></i></div></div>' +
        '<div class="xy-focus-side"><span class="xy-pill-btn is-soft">暂停</span><span class="xy-pill-btn is-ghost">休息</span></div></div></div>';
    }
    if (id === "music") {
      return '<div class="xy-island xy-island--music" role="img" aria-label="听歌状态示意：真实专辑封面的色彩与诚实进度">' +
        '<div class="xy-music-face"><div class="xy-cover" aria-hidden="true"></div><div class="xy-music-main"><div class="xy-track-name">晚风经过桌面</div><div class="xy-track-artist">汐屿电台 · 界面演绎曲目</div><div class="xy-progress"><span></span></div><div class="xy-music-times"><span>01:12</span><span>04:28</span></div></div>' +
        '<div class="xy-music-controls" aria-hidden="true"><span>‹</span><span class="xy-music-play">Ⅱ</span><span>›</span></div></div></div>';
    }
    return '<div class="xy-island xy-island--agent" role="img" aria-label="待确认状态示意：仅有需要决定的事情出现，标清来源，把选择留给人">' +
      '<div class="xy-agent-face"><span class="xy-diamond-wrap"><i class="xy-diamond" aria-hidden="true"></i></span><div><div class="xy-agent-kicker"><i aria-hidden="true"></i>待确认 · JUST IN TIME</div><div class="xy-agent-title">要把这份文档存为新版本吗？</div><div class="xy-agent-sub">来自「文档」· 需要你决定，才来问你</div></div><div class="xy-agent-actions" aria-hidden="true"><span>保存</span><span>暂不</span></div></div></div>';
  }

  function stateInfoMarkup(s) {
    return '<div class="xy-mode-info-no">' + s.no + " / 04 · " + s.enLong + "</div>" +
      "<h3>" + s.title + '</h3><div class="xy-mode-en">' + s.en + " · XIYU MOMENT</div>" +
      '<p class="xy-mode-quote">“' + s.quote + '”</p>' +
      '<div class="xy-mode-facts">' + s.facts.map((f) => '<div class="xy-mode-fact"><span>' + f + "</span></div>").join("") + "</div>" +
      '<p class="xy-mode-info-foot">' + s.foot + "</p>";
  }

  let focusTimer = null;
  let focusLeft = 25 * 60;

  function stopFocusTimer() {
    if (focusTimer) window.clearInterval(focusTimer);
    focusTimer = null;
  }

  function paintFocus() {
    const time = document.querySelector(".xy-focus-time");
    const ring = document.querySelector(".xy-focus-ring");
    if (!time || !ring) return;
    const mm = String(Math.floor(focusLeft / 60)).padStart(2, "0");
    const ss = String(focusLeft % 60).padStart(2, "0");
    time.textContent = mm + ":" + ss;
    ring.style.setProperty("--xy-progress", (360 * focusLeft / (25 * 60)).toFixed(2) + "deg");
    ring.firstElementChild.textContent = mm + ":" + ss;
  }

  function beginFocus() {
    stopFocusTimer();
    focusLeft = 25 * 60;
    paintFocus();
    focusTimer = window.setInterval(() => {
      if (!document.querySelector(".xy-island--focus")) { stopFocusTimer(); return; }
      if (focusLeft > 0) focusLeft -= 1;
      paintFocus();
    }, 1000);
  }

  function selectState(id, focus) {
    const s = states.find((x) => x.id === id) || states[0];
    const stage = document.querySelector("#tracks .xy-stage");
    if (!stage) return;
    stage.querySelectorAll(".xy-mode-tab").forEach((tab) => {
      const on = tab.dataset.state === s.id;
      tab.setAttribute("aria-selected", on ? "true" : "false");
      tab.tabIndex = on ? 0 : -1;
    });
    const diorama = stage.querySelector(".xy-diorama");
    const holder = stage.querySelector(".xy-island-stage");
    const info = stage.querySelector(".xy-mode-info");
    if (!diorama || !holder || !info) return;
    diorama.dataset.mode = s.id;
    holder.innerHTML = islandMarkup(s.id);
    info.innerHTML = stateInfoMarkup(s);
    const island = holder.firstElementChild;
    if (island && !reduced) {
      island.classList.add("xy-state-enter");
      info.classList.remove("xy-state-enter");
      void info.offsetWidth;
      info.classList.add("xy-state-enter");
    }
    stopFocusTimer();
    if (s.id === "focus") beginFocus();
    stage.dataset.state = s.id;
    if (focus) {
      const current = stage.querySelector('.xy-mode-tab[aria-selected="true"]');
      if (current) current.focus({ preventScroll: true });
    }
  }

  function buildStates() {
    const head = headerBlock(
      "02 / FOUR MOMENTS",
      "一枚小岛，<em>四种恰到好处的在场。</em>",
      "不是四种功能在抢注意力，而是四个被认真对待的此刻。点击切换，看它如何出现，又如何退后。"
    );
    const tabs = '<div class="xy-mode-tabs" role="tablist" aria-label="汐屿的四种状态">' +
      states.map((s, i) => '<button type="button" class="xy-mode-tab" role="tab" id="xy-tab-' + s.id + '" aria-selected="' + (i === 0 ? "true" : "false") + '" aria-controls="xy-island-panel" tabindex="' + (i === 0 ? "0" : "-1") + '" data-state="' + s.id + '"><span class="xy-tab-no">' + s.no + "</span><strong>" + s.tab + "</strong><small>" + s.en + "</small></button>").join("") + "</div>";
    const html = head + tabs +
      '<div class="xy-island-showcase xy-rise" style="--rise-delay:120ms">' +
        '<div class="xy-diorama" data-mode="rest">' +
          '<div class="xy-deskbar"><span>XIYU DESKTOP</span><span class="xy-desk-dots" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></span><span>09:41 · LIVE MOMENT</span></div>' +
          '<div class="xy-island-area" id="xy-island-panel" role="tabpanel" aria-labelledby="xy-tab-rest"><div class="xy-island-stage">' + islandMarkup("rest") + "</div></div>" +
          '<div class="xy-diorama-foot"><span>WINDOWS 10 / 11 · x64</span><b>给屏幕，留一点空白</b></div>' +
        "</div>" +
        '<div class="xy-mode-info" aria-live="polite">' + stateInfoMarkup(states[0]) + "</div>" +
      "</div>" +
      '<p class="xy-lead" style="margin-top:23px!important;max-width:640px;font-size:12px">* 此区为官网交互演绎，帮助你理解四种状态的设计分寸；真实产品以 Windows 原生应用为准。</p>';
    const section = putSection("#tracks", { classes: ["xy-states"], label: "一枚小岛，四种恰到好处的在场", html: html });
    if (!section) return;
    const stage = section.querySelector(".xy-stage");
    stage.querySelectorAll(".xy-mode-tab").forEach((tab, index, all) => {
      tab.addEventListener("click", () => selectState(tab.dataset.state, false));
      tab.addEventListener("keydown", (event) => {
        if (!["ArrowRight", "ArrowLeft", "Home", "End"].includes(event.key)) return;
        event.preventDefault();
        let next = index;
        if (event.key === "ArrowRight") next = (index + 1) % all.length;
        if (event.key === "ArrowLeft") next = (index - 1 + all.length) % all.length;
        if (event.key === "Home") next = 0;
        if (event.key === "End") next = all.length - 1;
        selectState(all[next].dataset.state, true);
      });
    });
    const panel = stage.querySelector("#xy-island-panel");
    if (panel) panel.setAttribute("aria-labelledby", "xy-tab-rest");
    const observer = new MutationObserver(() => {
      const active = stage.querySelector('.xy-mode-tab[aria-selected="true"]');
      if (panel && active) panel.setAttribute("aria-labelledby", active.id);
    });
    observer.observe(stage, { subtree: true, attributes: true, attributeFilter: ["aria-selected"] });
    selectState("rest", false);
  }

  /* ─────────────────── 03 · restraint as an editorial index ─────────── */
  function buildNotes() {
    const rows = [
      ["01", "不制造假进度。", "专注时，只展示真实剩余时间。暂停就是暂停，没有一条只作装饰的百分比。"],
      ["02", "不假装懂你。", "音乐保留真实封面的颜色。没有可信时长，就不画一条看起来正确的进度。"],
      ["03", "不替你决定。", "只有真正需要你决定的事才打断你。收起时不直接批准；确认之后，回到原来的页面。"]
    ];
    const html =
      '<span class="xy-orb xy-orb-a" aria-hidden="true"></span>' +
      '<div class="xy-notes-layout"><div class="xy-notes-intro"><div class="xy-kicker">03 / QUIET BY DESIGN</div>' +
      '<h2 class="xy-title">该出现时出现，<br><em>该安静时安静。</em></h2>' +
      '<p class="xy-aside-quote">一枚小岛的分寸感，<br>写在那些它选择「不」的时刻里。</p></div>' +
      '<div class="xy-index">' + rows.map(([no, title, body], i) =>
        '<article class="xy-index-row xy-rise" style="--rise-delay:' + (i * 110) + 'ms"><span class="xy-index-no">' + no + '</span><div><h3>' + title + '</h3><p>' + body + '</p></div><span class="xy-index-mark" aria-hidden="true">↗</span></article>'
      ).join("") + "</div></div>";
    putSection("#leaderboard", { classes: ["xy-notes"], label: "该出现时出现，该安静时安静", html: html });
  }

  /* ────────────────────── 04 · actual product images ────────────────── */
  function buildGallery() {
    const html =
      '<span class="xy-orb xy-orb-b" aria-hidden="true"></span>' +
      headerBlock("04 / IN REAL LIFE", "先看，<em>真样子。</em>", "不是概念图，也不是遥不可及的未来。下面这些画面，来自汐屿公开的真实界面。") +
      '<div class="xy-bento">' +
        '<figure class="xy-shot xy-shot-focus xy-rise" style="--rise-delay:60ms">' +
          '<img src="/official/assets/shot-focus.png" width="454" height="141" loading="lazy" decoding="async" alt="汐屿专注状态真实界面截图：暖象牙小岛、25 分钟倒计时、底部番茄红线、暂停与休息按钮">' +
          '<figcaption class="xy-shot-caption"><div><small>01 / FOCUS · 真实界面</small><h3>真实剩余时间，一眼就懂。</h3><p>美得很安静，也很诚实。</p></div><span class="xy-shot-arrow" aria-hidden="true">↗</span></figcaption>' +
        "</figure>" +
        '<figure class="xy-shot xy-shot-rest xy-rise" style="--rise-delay:150ms">' +
          '<img src="/official/assets/shot-rest.png" width="142" height="31" loading="lazy" decoding="async" alt="汐屿静息状态官方截图：暖象牙色小岛显示时间与天气">' +
          '<figcaption class="xy-shot-caption"><div><small>02 / REST · 真实界面</small><h3>静息，只要一点点。</h3></div></figcaption>' +
        "</figure>" +
        '<figure class="xy-shot xy-shot-settings xy-rise" style="--rise-delay:100ms">' +
          '<img src="/official/assets/shot-settings.png" width="706" height="599" loading="lazy" decoding="async" alt="汐屿设置窗口官方截图：外观、位置、页面管理、音乐、专注、待办与快捷方式等选项">' +
          '<figcaption class="xy-shot-caption"><div><small>03 / SETTINGS · 真实界面</small><h3>偏好，不藏起来。</h3><p>音乐、专注与健康提醒，还有每个你说了算的开关。</p></div><span class="xy-shot-arrow" aria-hidden="true">↗</span></figcaption>' +
        "</figure>" +
        '<figure class="xy-shot xy-shot-brand xy-rise" style="--rise-delay:190ms">' +
          '<div class="xy-brandcard-inner"><img src="/official/assets/xiyu-mark.png" width="111" height="111" loading="lazy" decoding="async" alt="汐屿应用图标"><div class="xy-brandcard-words"><span>一枚小岛，</span><br><span>安静地住在屏幕顶端。</span><small>XIYU · SINCE THE FIRST MOMENT</small></div></div>' +
          '<figcaption class="xy-shot-caption"><div><small>04 / XIYU · 免费开源</small><h3>它的名字，叫汐屿。</h3></div></figcaption>' +
        "</figure>" +
      "</div>";
    putSection("#showcase", { classes: ["xy-gallery"], label: "先看真样子，汐屿真实界面展示", html: html });
  }

  /* ───────────────────── 05 · four steps to a quieter screen ─────────── */
  function buildGuide() {
    const steps = [
      ["01", "下载并打开。", "支持 Windows 10 / 11 x64，免费开源。选择安装版，或解压即用的免安装版。", "WINDOWS x64"],
      ["02", "认识四种此刻。", "静息、专注、听歌、待确认。它不要求你一直看着，只在恰当的时机出现。", "REST · FOCUS · MUSIC · ASK"],
      ["03", "把注意力交还给屏幕。", "鼠标移入就展开，移开就自动收起。收起时，它不会替你批准任何操作。", "HOVER TO EXPAND"],
      ["04", "继续你本来在做的事。", "它会退到屏幕顶端，安静地陪着你。需要的时候，再靠近一点点。", "QUIETLY YOURS"]
    ];
    const html =
      '<span class="xy-orb xy-orb-a" aria-hidden="true"></span>' +
      headerBlock("05 / FIRST RUN", "开始使用，<br><em>只要四步。</em>", "不用学习一套复杂的操作。汐屿把自己，收进了一枚很小的岛里。") +
      '<div class="xy-path">' + steps.map(([no, title, body, tag], i) =>
        '<article class="xy-step xy-rise" style="--rise-delay:' + (i * 110) + 'ms"><span class="xy-step-no">' + no + "</span><h3>" + title + "</h3><p>" + body + '</p><span class="xy-step-tag">' + tag + "</span></article>"
      ).join("") + "</div>" +
      '<div class="xy-steps-bottom"><p>本地优先 · 不制造焦虑 · 把最后的决定留给人</p><a class="xy-text-link" href="#tracks">再看一眼四种此刻 <span aria-hidden="true">↓</span></a></div>';
    putSection("#guide", { classes: ["xy-steps"], label: "开始使用汐屿，只要四步", html: html });
  }

  /* ───────────────────────── 06 · design principles ──────────────────── */
  function buildPrinciples() {
    const items = [
      ["01", "克制", "只在必要的时候出现。不为了存在感，打断你的节奏。"],
      ["02", "真实", "每一条进度，都对应真实发生的事。不虚构，也不表演。"],
      ["03", "清晰", "该出现时明确，该收起时干脆。信息有来源，状态有交代。"],
      ["04", "尊重", "把注意力还给用户。把最后的决定，留给人。"]
    ];
    const html =
      headerBlock("06 / WHAT MATTERS", "安静，<em>也有自己的分量。</em>", "从产品体验、真实进度与用户选择，理解汐屿真正在乎的事。") +
      '<div class="xy-principles-grid">' + items.map(([no, title, body], i) =>
        '<article class="xy-principle xy-rise" data-ghost="' + no + '" style="--rise-delay:' + (i * 95) + 'ms"><div class="xy-principle-top"><span class="xy-principle-no">' + no + ' / 04</span><span class="xy-principle-glyph" aria-hidden="true"><i></i></span></div><h3>' + title + "</h3><p>" + body + "</p></article>"
      ).join("") + "</div>" +
      '<div class="xy-principles-quote xy-rise"><p>“给屏幕，留一点空白。<br><em>把注意力，还给你。</em>”</p><span>DESIGNED WITH RESTRAINT<br>BUILT FOR WINDOWS</span></div>';
    putSection("#selection", { classes: ["xy-principles"], label: "安静，也有自己的分量", html: html });
  }

  /* ───────────────────────── 07 · warm download finale ───────────────── */
  function buildDownload() {
    const html =
      '<div class="xy-download-copy"><div class="xy-kicker">07 / TAKE A LITTLE SPACE</div>' +
        '<h2 class="xy-title">把桌面，<br><em>留白一点。</em></h2>' +
        '<p class="xy-lead">给屏幕，留一点空白。汐屿是一款安静的 Windows 桌面小岛，免费开源，支持 Windows 10 / 11 x64。</p>' +
        '<div class="xy-download-actions"><button type="button" class="xy-btn-primary" data-xy-release-open aria-haspopup="dialog" aria-controls="xy-release-dialog"><span>获取汐屿</span><i aria-hidden="true">↓</i></button><a class="xy-btn-secondary" href="#showcase">看看真实样子</a></div>' +
        '<div class="xy-download-meta"><span>Windows 10 / 11 · x64</span><span>免费开源 · MIT</span><span>安装版 / 免安装版</span></div>' +
        '<p class="xy-download-note">当前公开预览 ' + RELEASE_VERSION + '，未签名预发布。点击「获取汐屿」在本站选择版本，下载后请核对 SHA-256。</p>' +
      "</div>" +
      '<div class="xy-desktop-art" aria-label="暖象牙小岛在桌面顶端的示意画面">' +
        '<span class="xy-art-chip one"><i></i>4 种此刻</span><span class="xy-art-chip two"><i></i>0 多余打扰</span>' +
        '<div class="xy-window"><div class="xy-window-bar"><span>XIYU · DESKTOP</span><span>—　□　×</span></div>' +
          '<div class="xy-window-island"><strong class="xy-rest-time">12:39</strong><span class="xy-rest-rule"></span><span><i class="xy-weather-dot" aria-hidden="true"></i>晴 · 30°</span></div>' +
          '<div class="xy-window-caption"><b>此刻，刚刚好。</b>专注 / 音乐 / 静息 / 待确认</div>' +
        "</div>" +
      "</div>";
    putSection("#benefits", { id: "download", classes: ["xy-download"], label: "下载汐屿，把桌面留白一点", html: html });
  }

  /* ─────────────────────── closing + official footer ────────────────── */
  function buildFinal() {
    const finalSection = Array.from(document.querySelectorAll("main > section.event-section")).find((s) => !s.id && /下一件好产品|从你开始|立即报名/.test(s.textContent || ""));
    if (!finalSection) return;
    const html =
      '<div class="xy-final-mark"><span class="xy-brand-isle" aria-hidden="true"></span></div>' +
      '<div class="xy-kicker">YOUR SCREEN, A LITTLE SPACE</div>' +
      '<h2>给屏幕，<br><em>留一点空白。</em></h2>' +
      '<p>该出现时出现，该安静时安静。<br>一枚住在 Windows 桌面顶端的安静小岛。</p>' +
      '<div class="xy-final-actions"><a class="xy-final-download" href="#download">免费下载汐屿 <span aria-hidden="true">↓</span></a><a class="xy-final-ghost" href="#tracks">再看一眼四种此刻 <span aria-hidden="true">↗</span></a></div>' +
      '<p class="xy-final-foot">XIYU 1.0 · WINDOWS 10 / 11 x64 · FREE &amp; OPEN SOURCE · MIT</p>';
    putSection("main > section.event-section:not([id])", { classes: ["xy-final"], label: "给屏幕，留一点空白", html: html });
    if (finalSection.id) finalSection.removeAttribute("id");
  }

  function buildFooter() {
    if (document.querySelector(".xiyu-footer")) return;
    const footer = document.createElement("footer");
    footer.className = "xiyu-footer";
    footer.setAttribute("aria-label", "汐屿官网页脚");
    footer.innerHTML =
      '<div class="xy-footer-in"><div class="xy-footer-main">' +
        '<div class="xy-footer-brand">' + lockup("") +
          '<p>汐屿是一款安静的 Windows 桌面小岛。专注、音乐、天气与待确认的事，在你需要时出现；其余时候，退到屏幕顶端。</p></div>' +
        '<div class="xy-footer-col"><h4>页面</h4><a href="#tracks">四种此刻</a><a href="#showcase">真实样子</a><a href="#guide">使用节奏</a><a href="#selection">设计原则</a></div>' +
        '<div class="xy-footer-col"><h4>产品</h4><a href="#download">下载汐屿</a><span>Windows 10 / 11 x64</span><span>免费开源 · MIT</span></div>' +
        '<div class="xy-footer-col"><h4>当前版本</h4><a href="#download">下载汐屿</a><span>' + RELEASE_VERSION + '</span><span>公开预览 · 未签名</span><span>MIT Open Source</span></div>' +
      '</div><div class="xy-footer-bottom"><span>© 2026 XIYU · 汐屿　/　给屏幕，留一点空白。</span><span>DESIGNED WITH RESTRAINT · BUILT FOR WINDOWS</span></div></div>';
    const shell = document.querySelector(".footerScrollShell");
    if (shell && shell.parentNode) shell.parentNode.insertBefore(footer, shell.nextSibling);
    else document.body.appendChild(footer);
  }

  /* ──────────────── 08 · on-site release chooser (no legacy-site hop) ────── */
  let releaseTrigger = null;
  function buildReleaseDialog() {
    const existing = document.getElementById("xy-release-dialog");
    if (existing) return existing;
    if (!RELEASE) return null;

    const card = (key, no, badge, kind, featured) => {
      const asset = RELEASE[key];
      return '<article class="xy-release-card' + (featured ? " is-featured" : "") + '">' +
        '<div class="xy-release-card-top"><span class="xy-release-index">' + no + ' / 02</span><span class="xy-release-badge">' + badge + '</span></div>' +
        '<div class="xy-release-card-title"><h3>' + asset.name + '</h3><span class="xy-release-size">' + asset.size + '</span></div>' +
        '<p class="xy-release-detail">' + asset.detail + '</p>' +
        '<div class="xy-release-file"><span>' + kind + '</span><code>' + asset.filename + '</code></div>' +
        '<a class="xy-release-download xy-release-download--' + key + '" href="' + asset.url + '" target="_blank" rel="noopener noreferrer"><span>下载' + asset.name + '</span><span aria-hidden="true">↓</span></a>' +
        '<details class="xy-release-hash"><summary>查看 SHA-256 校验值</summary><code>' + asset.sha256 + '</code></details>' +
        '</article>';
    };

    const dialog = document.createElement("dialog");
    dialog.id = "xy-release-dialog";
    dialog.className = "xy-release-dialog";
    dialog.setAttribute("aria-labelledby", "xy-release-title");
    dialog.setAttribute("aria-describedby", "xy-release-desc");
    dialog.innerHTML =
      '<div class="xy-release-shell">' +
        '<div class="xy-release-top">' +
          '<div class="xy-release-edition"><span class="xy-release-pulse" aria-hidden="true"></span><span>XIYU DESKTOP</span><i aria-hidden="true"></i><strong>' + RELEASE.version + '</strong></div>' +
          '<button type="button" class="xy-release-close" data-xy-release-close aria-label="关闭下载选项"><span aria-hidden="true">×</span></button>' +
        '</div>' +
        '<div class="xy-release-heading"><div><span class="xy-release-kicker">CHOOSE YOUR XIYU</span>' +
          '<h2 id="xy-release-title">选一个版本，<em>把桌面留白一点。</em></h2></div>' +
          '<div class="xy-release-emblem" aria-hidden="true"><span class="xy-release-rainbow"></span><span class="xy-release-isle"><i></i><b></b></span></div>' +
        '</div>' +
        '<p class="xy-release-intro" id="xy-release-desc">' + RELEASE.platform + ' · ' + RELEASE.license + ' · 免费开源。<br>当前为公开预览，附件未签名；下载后请核对 <span class="xy-release-nowrap">SHA-256</span>。</p>' +
        '<div class="xy-release-grid">' +
          card("installer", "01", "推荐给大多数桌面", "安装程序", true) +
          card("portable", "02", "解压即用 · 不写登记", "免安装压缩包", false) +
        '</div>' +
        '<div class="xy-release-foot"><div class="xy-release-provenance"><span class="xy-release-shield" aria-hidden="true">✓</span><p><strong>真实的桌面应用，会安静住进你的 Windows。</strong><br>附件由汐屿的 GitHub Releases 直接提供；选好版本，即可从这一页开始下载。</p></div>' +
          '<a class="xy-release-checks" href="' + RELEASE.checksum.url + '" target="_blank" rel="noopener noreferrer">SHA256SUMS.txt <span aria-hidden="true">↗</span></a></div>' +
        '<div class="xy-release-bottom"><button type="button" class="xy-release-return" data-xy-release-close>先不下载，继续逛逛 <span aria-hidden="true">→</span></button><span>XIYU 1.0 · BUILT FOR QUIET MOMENTS</span></div>' +
      '</div>';
    document.body.appendChild(dialog);
    return dialog;
  }

  function setupReleaseDialog() {
    const dialog = buildReleaseDialog();
    if (!dialog || dialog.dataset.xyBound) return;
    dialog.dataset.xyBound = "true";
    const syncScrollLock = () => {
      document.documentElement.classList.toggle("xy-release-open", dialog.open);
    };
    document.addEventListener("click", (event) => {
      const target = event.target instanceof Element ? event.target : null;
      if (!target) return;
      const opener = target.closest("[data-xy-release-open]");
      if (opener) {
        event.preventDefault();
        releaseTrigger = opener;
        if (dialog.open) return;
        if (typeof dialog.showModal === "function") {
          dialog.showModal();
          syncScrollLock();
          const primary = dialog.querySelector(".xy-release-download");
          if (primary) primary.focus({ preventScroll: true });
        } else {
          dialog.setAttribute("open", "");
          window.location.hash = "download";
        }
        return;
      }
      if (target.closest("[data-xy-release-close]") && dialog.open) dialog.close();
    });
    /* A click on the native backdrop targets the dialog box itself. */
    dialog.addEventListener("click", (event) => {
      if (event.target === dialog) dialog.close();
    });
    dialog.addEventListener("close", () => {
      syncScrollLock();
      if (releaseTrigger && document.contains(releaseTrigger)) releaseTrigger.focus({ preventScroll: true });
      releaseTrigger = null;
    });
    dialog.addEventListener("cancel", syncScrollLock);
  }

  /* ───────────────────────────── interaction ─────────────────────────── */
  function updateClocks() {
    const now = new Date();
    const hh = String(now.getHours()).padStart(2, "0");
    const mm = String(now.getMinutes()).padStart(2, "0");
    const date = (now.getMonth() + 1) + "月" + now.getDate() + "日 · 周" + "日一二三四五六"[now.getDay()];
    document.querySelectorAll(".xy-rest-time").forEach((el) => { el.textContent = hh + ":" + mm; });
    document.querySelectorAll(".xy-rest-date").forEach((el) => { el.textContent = date; });
  }

  function updateHeaderTone() {
    const header = document.querySelector(".payathon-site-header");
    const download = document.getElementById("download");
    if (!header || !download) return;
    const r = download.getBoundingClientRect();
    const h = header.getBoundingClientRect();
    // Only switch ink after ivory actually sits behind the visible header.
    // At a section boundary the dark theme remains the safe, readable choice.
    const ivoryCoversHeader = r.top <= Math.max(0, h.top) + 4 && r.bottom >= h.bottom - 4;
    header.classList.toggle("is-light-nav", ivoryCoversHeader);
  }

  function setupRevealAndNavigation() {
    updateHeaderTone();
    if (!window.__xyHeaderToneBound) {
      window.__xyHeaderToneBound = true;
      window.addEventListener("scroll", updateHeaderTone, { passive: true });
      window.addEventListener("resize", updateHeaderTone, { passive: true });
    }
    if ("IntersectionObserver" in window) {
      const reveal = new IntersectionObserver((entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("xy-inview");
            reveal.unobserve(entry.target);
          }
        });
      }, { threshold: 0.08, rootMargin: "0px 0px -4% 0px" });
      document.querySelectorAll(".xy-stage").forEach((stage) => reveal.observe(stage));

      const side = document.querySelector(".xy-sidebar");
      const links = Array.from(document.querySelectorAll(".xy-side-nav-link"));
      if (side) {
        const show = new IntersectionObserver((entries) => {
          entries.forEach((entry) => {
            if (entry.isIntersecting) {
              const id = entry.target.id;
              links.forEach((a) => a.classList.toggle("is-active", a.dataset.target === id));
            }
          });
        }, { rootMargin: "-24% 0px -60% 0px", threshold: 0 });
        links.forEach((a) => { const target = document.getElementById(a.dataset.target); if (target) show.observe(target); });
        const visibility = () => side.classList.toggle("is-visible", window.scrollY > Math.min(720, window.innerHeight * 0.74));
        window.addEventListener("scroll", visibility, { passive: true });
        visibility();
        links.forEach((a) => a.addEventListener("click", () => {
          links.forEach((x) => x.classList.toggle("is-active", x === a));
        }));
      }
    } else {
      document.querySelectorAll(".xy-stage").forEach((stage) => stage.classList.add("xy-inview"));
      const side = document.querySelector(".xy-sidebar");
      if (side) side.classList.remove("is-visible");
    }
    document.querySelectorAll(".xy-header-link, .xy-nav-download, .xy-side-nav-link, .xy-final a, .xy-text-link").forEach((a) => {
      a.addEventListener("click", () => {
        const toggle = document.querySelector(".siteMenuToggle");
        if (toggle && toggle.getAttribute("aria-expanded") === "true") toggle.click();
      });
    });
    const brand = document.querySelector(".siteMenuBrand .brand");
    if (brand) brand.addEventListener("click", () => window.scrollTo({ top: 0, behavior: reduced ? "auto" : "smooth" }));
  }

  let lastState = "";
  function rebuildChanged() {
    /* Idempotent re-entry for late original-script updates. */
    patchHero();
    buildTicker();
    patchValue();
    buildStates();
    buildNotes();
    buildGallery();
    buildGuide();
    buildPrinciples();
    buildDownload();
    buildFinal();
    buildFooter();
    setupReleaseDialog();
    updateClocks();
  }

  function boot() {
    if (!document.querySelector("main") || document.documentElement.dataset.xiyuBooted) return;
    document.documentElement.dataset.xiyuBooted = "true";
    patchDocument();
    patchHeader();
    /* One pass before listeners: everything below is synchronous DOM work. */
    patchHero();
    buildTicker();
    patchValue();
    buildStates();
    buildNotes();
    buildGallery();
    buildGuide();
    buildPrinciples();
    buildDownload();
    buildFinal();
    buildFooter();
    setupReleaseDialog();
    updateClocks();
    window.setInterval(updateClocks, 30000);
    setupRevealAndNavigation();
    /* Original modules can finish a few late paint/measure cycles; ensure our
       event-specific stages remain present without distaching their controls. */
    window.setTimeout(() => {
      patchDocument();
      patchHeader();
      patchHero();
      buildFooter();
      setupReleaseDialog();
      setupRevealAndNavigation();
    }, 900);
    lastState = "ready";
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
})();
