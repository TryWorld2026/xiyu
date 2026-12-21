/* 汐屿 XIYU · thin official-site layer over the original live Payathon engines. Reuses original hero/header visuals, warm XIYU island and release chooser. */
(function () {
  "use strict";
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
function patchDocument(){document.documentElement.classList.add("xiyu-official");document.body.classList.add("xiyu-official");document.documentElement.lang="zh-CN";document.documentElement.dataset.themeLock="dark";document.documentElement.dataset.xiyuBrand="official";document.documentElement.style.setProperty("--payathon-accent","#ffb18d");document.documentElement.dataset.payathonPalette="9";document.title="汐屿 XIYU · 给屏幕，留一点空白。";setMeta("name","description","汐屿是一款安静、免费开源的 Windows 桌面灵动岛。静息、专注、听歌、天气与待确认的事，在该出现时出现。最新公开预览 v1.0.0-preview.11，支持 Windows 10 / 11 x64。");setMeta("name","theme-color","#0c0a0b");setMeta("property","og:title","汐屿 XIYU · 给屏幕，留一点空白。");setMeta("property","og:description","一枚住在 Windows 桌面顶端的暖象牙小岛。该出现时出现，该安静时安静。");setMeta("property","og:type","website");let icon=document.querySelector('link[rel="icon"]');if(icon){icon.setAttribute("href","/official/assets/xiyu-mark.webp");}}
function patchHeader(){const brand=document.querySelector(".siteMenuBrand .brand");if(brand){brand.innerHTML=lockup("");brand.setAttribute("href","#top");brand.setAttribute("aria-label","汐屿 XIYU 首页");}const links=document.querySelector(".siteMenuLinks");if(links&&!links.dataset.xiyuPatched){links.dataset.xiyuPatched="true";links.innerHTML=[["特点","#value"],["四种此刻","#tracks"],["设计原则","#showcase"],["如何开始","#guide"],["下载","#download"]].map(([label,href])=>'<a class="xy-header-link" href="'+href+'">'+label+'</a>').join("");}const actions=document.querySelector(".navActions");if(actions&&!actions.dataset.xiyuPatched){actions.dataset.xiyuPatched="true";actions.innerHTML='<a class="navButton navButtonDark xy-nav-download" href="#download"><span>免费下载</span><i class="xy-nav-arrow" aria-hidden="true">→</i></a>';}}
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
    const stage = document.querySelector(".xy-f-moments .xy-stage");
    if (!stage) return;
    stage.querySelectorAll(".xy-mode-tab").forEach((tab) => {
      const on = tab.dataset.state === s.id;
      tab.setAttribute("aria-selected", on ? "true" : "false");
      tab.tabIndex = on ? 0 : -1;
      tab.classList.toggle("is-active", on);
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
      /* Build the initial rest state without a synchronous offsetWidth read.
         Reads here force a full-page layout before the first paint. For later
         user clicks, restart the info entrance on the next frame instead. */
      if (focus) {
        info.classList.remove("xy-state-enter");
        requestAnimationFrame(() => { if (info.isConnected) info.classList.add("xy-state-enter"); });
      } else {
        info.classList.add("xy-state-enter");
      }
    }
    stopFocusTimer();
    if (s.id === "focus") beginFocus();
    stage.dataset.state = s.id;
    if (focus) {
      const current = stage.querySelector('.xy-mode-tab[aria-selected="true"]');
      if (current) current.focus({ preventScroll: true });
    }
  }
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

  /* ══════════════════════════════════════════════════════════════════════
     XIYU · FAITHFUL LAYER / 2026
     The live Payathon engine stays in charge of the hero, the WebGL medals,
     the white benefit carousel and their motion. This layer changes only
     what the visitor reads and touches; it does not replace those stages.
     ══════════════════════════════════════════════════════════════════════ */
  const FF = {
    value: "它不抢镜。只是刚刚好在。",
    moments: [
      { id: "rest", no: "01", label: "静息", en: "REST", title: "静息，只留此刻。", body: "时间、日期与天气，收进一枚安静的暖色小岛。没有外框，也不催促。", note: "DEFAULT · NO OUTLINE" },
      { id: "focus", no: "02", label: "专注", en: "FOCUS", title: "专注，真实地流逝。", body: "沿内缘流动的细线，对应真正剩下的时间。暂停，就不再倒数。", note: "25:00 · REAL REMAINING" },
      { id: "music", no: "03", label: "听歌", en: "MUSIC", title: "音乐，保留自己的颜色。", body: "封面不必向界面妥协，进度贴着下缘走过，不虚构一个百分比。", note: "ORIGINAL COVERS · HONEST PROGRESS" },
      { id: "agent", no: "04", label: "待确认", en: "ASK", title: "确认，才亮起中央菱形。", body: "只在真实需要决定时出现，并标明来源。收起层不代你批准任何操作。", note: "ONLY WHEN IT MATTERS" }
    ],
    notes: [
      ["01", "克制", "只在必要的时候出现。不为了存在感，打断你的节奏。"],
      ["02", "真实", "每一条进度都对应真实发生的事。不虚构，也不表演。"],
      ["03", "清晰", "该出现时明确，该收起时干脆。信息有来源，状态有交代。"],
      ["04", "信任", "收起时不替你批准操作，把最后的决定留给人。"]
    ]
  };

  function patchRaceBand() {
    const sec = document.getElementById("race-partners");
    if (!sec) return;
    if (sec.querySelector(".xy-band-content")) return;
    const words = ["静息 REST", "专注 FOCUS", "听歌 MUSIC", "待确认 ASK", "暖象牙 IVORY", "小米粒 TERRA", "免费开源 OPEN SOURCE", "WINDOWS 10 / 11 x64"];
    const set = words.map((w, i) => '<span class="xy-band-word">' + w + '<sup>0' + ((i % 4) + 1) + '</sup></span>').join('<i class="xy-band-star" aria-hidden="true">✦</i>');
    sec.classList.add("xy-absorbed", "xy-race-rewrite");
    /* Keep the archived children mounted: the original RacePartners module
       initializes from them even when its network code arrives after boot. */
    const band = document.createElement("div");
    band.className = "xy-band-content";
    band.innerHTML =
      '<div class="xy-band-eyebrow"><i></i><span>一枚小岛，几种刚刚好的在场</span><i></i></div>' +
      '<div class="xy-band-window" aria-label="汐屿关键词：静息、专注、听歌、待确认、暖象牙、免费开源、Windows 10 与 11 x64"><div class="xy-band-track">' + set + '<i class="xy-band-star" aria-hidden="true">✦</i>' + set + '<i class="xy-band-star" aria-hidden="true">✦</i></div></div>';
    sec.appendChild(band);
  }

  function buildMoments() {
    const tracks = document.getElementById("tracks");
    if (!tracks || document.getElementById("xiyu-moments")) return;
    const tabs = FF.moments.map((m, i) => '<button type="button" role="tab" class="xy-mode-tab' + (i === 0 ? " is-active" : "") + '" id="xy-tab-' + m.id + '" aria-controls="xy-island-panel" aria-selected="' + (i === 0) + '" tabindex="' + (i === 0 ? "0" : "-1") + '" data-state="' + m.id + '"><span>' + m.no + '</span><b>' + m.label + '</b><small>' + m.en + '</small></button>').join("");
    const section = document.createElement("section");
    section.id = "xiyu-moments";
    section.className = "xy-f-moments";
    section.setAttribute("aria-labelledby", "xy-moments-title");
    section.innerHTML =
      '<div class="xy-moments-inner xy-stage" data-state="rest">' +
        '<div class="xy-f-kicker"><i></i><span>THE MOMENTS · 四种恰到好处的在场</span><i></i></div>' +
        '<h2 id="xy-moments-title">一枚小岛，<em>四种分寸。</em></h2>' +
        '<p class="xy-f-lead">它不要求你一直看着。需要时亮起，其余时候，退到屏幕顶端。</p>' +
        '<div class="xy-mode-tabs" role="tablist" aria-label="汐屿的四种此刻">' + tabs + '</div>' +
        '<div class="xy-island-showcase">' +
          '<div class="xy-diorama" data-mode="rest">' +
            '<div class="xy-deskbar"><i></i><i></i><i></i><span>XIYU / ONE QUIET MOMENT</span><b>WEB INTERPRETATION</b></div>' +
            '<div class="xy-island-area"><div class="xy-island-stage" id="xy-island-panel" role="tabpanel" aria-labelledby="xy-tab-rest" aria-live="polite">' + islandMarkup("rest") + '</div></div>' +
            '<div class="xy-diorama-foot"><span><i></i>一枚暖象牙小岛</span><span>把注意力还给屏幕</span></div>' +
          '</div>' +
          '<div class="xy-mode-info" aria-live="polite"></div>' +
        '</div>' +
        '<p class="xy-f-demo-note">网页交互演绎 · 四种状态可点击切换，计时为真实倒计时；音乐为界面演示，不播放音频。</p>' +
      '</div>';
    tracks.parentNode.insertBefore(section, tracks.nextSibling);
    /* Reuse the audited interaction controller from the previous edition. */
    const root = section.querySelector(".xy-island-inner, [data-island]");
    selectState("rest", false);
    const tabsEl = section.querySelectorAll(".xy-mode-tab");
    tabsEl.forEach((btn) => {
      btn.addEventListener("click", () => selectState(btn.dataset.state, true));
      btn.addEventListener("keydown", (e) => {
        const cur = Array.prototype.indexOf.call(tabsEl, btn);
        let next = cur;
        if (e.key === "ArrowRight") next = (cur + 1) % tabsEl.length;
        else if (e.key === "ArrowLeft") next = (cur - 1 + tabsEl.length) % tabsEl.length;
        else if (e.key === "Home") next = 0;
        else if (e.key === "End") next = tabsEl.length - 1;
        else return;
        e.preventDefault(); tabsEl[next].focus(); selectState(tabsEl[next].dataset.state, true);
      });
    });
  }

  function patchValueCopy() {
    const section = document.getElementById("value");
    if (!section) return;
    const title = section.querySelector("h2");
    if (title) title.innerHTML = '它不抢镜。<br><em class="xy-inline-em">只是刚刚好在。</em>';
    const items = [
      ["先退后。", "不打扰，是它理解的第一件事。把安静，还给屏幕。"],
      ["再靠近。", "需要时，它才出现。专注、音乐、天气与待办，都在恰当的时机。"],
      ["把选择留给你。", "信息可以出现，但决定属于你。需要确认时，才轻轻提醒。"]
    ];
    section.querySelectorAll(".benefit-grid article").forEach((a, i) => {
      if (!items[i]) return;
      const h = a.querySelector("h3"), p = a.querySelector("p");
      if (h) h.textContent = items[i][0];
      if (p) p.textContent = items[i][1];
      a.classList.add("xy-f-value-card");
    });
  }

  function patchMedals() {
    const awards = document.getElementById("awards");
    if (!awards) return;
    awards.classList.add("xy-f-awards");
    const awardsTitle = document.getElementById("awards-title");
    if (awardsTitle) awardsTitle.textContent = "不止一种好看，是懂得何时安静。";
    const awardsLead = awards.querySelector(".event-section-head > p:not(.event-english-title):not(.reward-total)");
    if (awardsLead) awardsLead.textContent = "四种恰到好处的在场，一枚安静的小岛。";
    const total = awards.querySelector(".reward-total");
    if (total) {
      total.setAttribute("aria-label", "四种此刻，一枚安静的桌面小岛");
      total.innerHTML = '<span class="xy-reward-kicker">FOUR MOMENTS · ONE QUIET ISLAND</span><strong class="xy-reward-big">04</strong><span class="xy-reward-unit">种恰到好处的在场</span>';
    }
    const summary = awards.querySelectorAll(".reward-summary");
    if (summary[0]) { const h = summary[0].querySelector("h3"), p = summary[0].querySelector("p"); if (h) h.textContent = "日常的两件小事"; if (p) p.textContent = "静息与专注，各有自己的节奏。"; }
    if (summary[1]) { const h = summary[1].querySelector("h3"), p = summary[1].querySelector("p"); if (h) h.textContent = "需要时才出现"; if (p) p.textContent = "音乐、天气与待确认，恰到好处地加入。"; }
    const meds = awards.querySelector(".reward-medals");
    if (meds) meds.setAttribute("aria-label", "四种此刻的设计材质与细节");
    const labels = [["静息", "REST"], ["专注", "FOCUS"], ["音乐", "MUSIC"], ["天气", "WEATHER"], ["待确认", "ASK"]];
    awards.querySelectorAll(".reward-medal-heading").forEach((h, i) => {
      if (!labels[i]) return;
      const small = h.querySelector("small"), spans = h.querySelectorAll("span");
      if (small) small.textContent = h.closest(".reward-medal-track") ? ["日常", "日常", "恰到好处", "恰到好处", "恰到好处"][i] : small.textContent;
      if (spans[0]) spans[0].textContent = labels[i][0];
      if (spans[1]) spans[1].textContent = labels[i][1];
      const title = h.querySelector("h3"); if (title) title.setAttribute("aria-label", labels[i][0] + " " + labels[i][1]);
    });
    awards.querySelectorAll(".reward-medal-track").forEach((t, i) => { if (labels[i]) t.setAttribute("data-xiyu-state", labels[i][1]); });
    awards.querySelectorAll(".reward-summary").forEach((s) => { if (s.style.getPropertyValue("--accent")) s.style.setProperty("--accent", "#ffb18d"); });
    const stage = awards.querySelectorAll(".reward-medal-stage");
    stage.forEach((s) => { s.setAttribute("aria-label", "按住拖动奖牌，查看材质与光影；松开复位"); });
    /* The live engine paints a metal strip over each .reward-medal-prize.
       Its three text columns are ordinary DOM nodes; these are the traits
       revealed when a strip is rubbed away, never money or rankings. */
    const prizes = [
      ["留白", "· 01", "NO OUTLINE"], ["此刻", "· 25", "12:39"], ["天气", "· 03", "CLEAR"],
      ["真实剩余", "· 25", "TRUE TIME"], ["小憩", "· 05", "BREATHE"], ["继续", "· 01", "YOUR PACE"],
      ["音乐", "· 03", "PLAY ON"], ["天气", "· 04", "BREEZE"], ["确认", "· 05", "ASK ME"]
    ];
    /* Three smaller cards keep their prize node directly under the item. */
    awards.querySelectorAll(".reward-medal-prize").forEach((prize, i) => {
      const p = prizes[i]; if (!p) return;
      const n = prize.querySelector(".reward-medal-name"), c = prize.querySelector(".reward-medal-count"), strong = prize.querySelector(".reward-medal-amount strong");
      if (n) n.textContent = p[0]; if (c) c.textContent = p[1]; if (strong) strong.textContent = p[2];
      prize.setAttribute("aria-label", p[0] + "，" + p[2]);
    });
    awards.querySelectorAll(".reward-medal-item").forEach((item, i) => {
      const slot = i < 6 ? Math.floor(i / 3) : i - 4;
      const label = ["静息", "专注", "音乐", "天气", "待确认"][slot] || "汐屿";
      item.setAttribute("aria-label", label + "状态的设计展示：金属、纹理与光影的小小细节");
      const button = item.querySelector(".reward-medal-stage"); if (button) button.setAttribute("aria-label", "按住拖动，感受" + label + "奖牌的光影；方向键摆动，Escape 复位");
    });
    awards.querySelectorAll(".reward-medal-track").forEach((t, i) => { t.setAttribute("aria-label", ["静息 · 留白", "专注 · 真实剩余", "音乐 · 自由播放", "天气 · 恰好的温度", "待确认 · 留给你决定"][i] || "汐屿"); });
    awards.querySelectorAll(".reward-scratch-cover").forEach((c) => c.setAttribute("aria-label", "按住拖动，揭开质感；或按回车、空格直接揭开"));
    const notes = awards.querySelectorAll(".reward-notes p");
    const factualNotes = ["四种此刻，是四种恰到好处的分寸。", "界面状态为网页交互演绎，真实桌面效果以汐屿官方发布版本为准。", "奖牌上的金属、纹理与光影，是暗色展台上的一点工艺感。", "最新公开预览 " + RELEASE_VERSION + " · Windows 10 / 11 x64 · MIT。"];
    notes.forEach((p, i) => { if (factualNotes[i]) p.textContent = factualNotes[i]; else p.style.display = "none"; });
  }

  function patchLeaderboard() {
    const sec = document.getElementById("leaderboard");
    if (!sec) return;
    const rows = [
      ["01", "静息时，不多画一圈边框。", "REST", "时间、日期与天气收成必要的一瞥。安静，不需要被装饰得很响。"],
      ["02", "专注时，只展示真实剩余。", "FOCUS", "1、25、45 分钟三种预设。暂停就不再倒数，休息是另一种完成。"],
      ["03", "进度沿内缘安静流动。", "PROGRESS", "音乐与专注共用的表达。它对应真实发生的事，不制造虚假的百分比。"],
      ["04", "音乐保留封面原本的颜色。", "MUSIC", "不为界面统一色调抹去专辑的情绪；播放进度老老实实走过下缘。"],
      ["05", "只在需要确认时亮起菱形。", "ASK", "中央的微光意味着此刻真的需要你。标清真实来源，不靠闪烁制造紧迫。"],
      ["06", "收起时，不替你批准任何事。", "PERMISSION", "操作留在原生页面。看见消息与做出决定之间，永远留给你一步。"],
      ["07", "把外观交还给你的桌面。", "APPEARANCE", "浅色、深色或跟随系统。17 页设置，把音乐、健康提醒与快捷方式都讲清楚。"],
      ["08", "免费、开源、本地优先。", "OPEN SOURCE", "MIT 许可证，支持 Windows 10 / 11 x64。最新公开预览 " + RELEASE_VERSION + "。"]
    ];
    sec.classList.add("xy-rewritten", "xy-f-notes");
    sec.innerHTML =
      '<div class="xy-rw-inner"><div class="xy-f-kicker"><i></i><span>DESIGN NOTES · 那些看不见的克制</span><i></i></div>' +
      '<h2 id="xy-notes-title">不喧哗，<em>是设计出来的。</em></h2>' +
      '<p class="xy-f-lead">四处不打扰的选择，决定了小岛在屏幕上的分寸。</p>' +
      '<div class="xy-notes-table" role="list" aria-label="汐屿的八条设计笔记">' + rows.map((r, i) =>
        '<article class="xy-note-row" role="listitem" data-tone="' + (i % 4) + '"><span class="xy-note-no">' + r[0] + '</span><span class="xy-note-glyph" aria-hidden="true"><i></i></span><div class="xy-note-main"><h3>' + r[1] + '</h3><p>' + r[3] + '</p></div><span class="xy-note-tag">' + r[2] + '</span><span class="xy-note-arrow" aria-hidden="true">↗</span></article>'
      ).join("") + '</div><p class="xy-f-footnote">不是功能清单，而是我们决定如何对待你的注意力。</p></div>';
  }

  function patchGallery() {
    const sec = document.getElementById("showcase");
    if (!sec) return;
    const cards = [
      ["xy-f-focus", "官方界面截图", "01 / FOCUS · 专注", "24:59，是真正剩下的时间。", "奶油色的运行时界面里，红陶圆环与番茄专注的真实读数。它不催你，只如实告诉你：此刻还剩多少。", "/official/assets/shot-focus.png", "454", "141", "汐屿真实程序捕获：奶油色专注运行时界面显示 24:59、红陶圆环与暂停、休息控件"],
      ["xy-f-rest", "官方界面截图", "02 / REST · 静息", "安静，是默认状态。", "没有额外的外轮廓。时间与天气就那样轻轻地待着，像桌面上的一小块留白。", "/official/assets/shot-rest.png", "142", "31", "汐屿静息状态公开截图：暖象牙小岛显示时间与天气"],
      ["xy-f-settings", "官方界面截图", "03 / SETTINGS · 外观", "17 页设置，不把偏好藏起来。", "浅色、深色或跟随系统。从音乐、专注、健康提醒到天气与快捷方式，每一个开关都由你决定。", "/official/assets/shot-settings.png", "706", "599", "汐屿公开设置窗口截图：外观与多项偏好选项"],
      ["xy-f-brand", "XIYU 1.0 · 免费开源", "04 / OPEN SOURCE · 关于", "一枚小岛，有自己的名字。", "汐屿，取自潮水与岛。MIT 许可证，Windows 10 / 11 x64，当前公开预览 " + RELEASE_VERSION + "。", "/official/assets/xiyu-mark.webp", "256", "256", "汐屿应用图标：蓝色圆角方形中的浅色潮汐线条"]
    ];
    sec.classList.add("xy-rewritten", "xy-f-gallery");
    sec.innerHTML =
      '<div class="xy-rw-inner"><div class="xy-f-kicker"><i></i><span>GALLERY · 官方真实界面</span><i></i></div>' +
      '<h2 id="xy-gallery-title">先看看，<em>它本来的样子。</em></h2>' +
      '<p class="xy-f-lead">不是概念图。以下画面来自汐屿公开发布的桌面应用界面。</p>' +
      '<div class="xy-f-bento">' + cards.map((c, i) =>
        '<figure class="xy-f-shot ' + c[0] + '" data-xy-reveal style="--d:' + (i * 80) + 'ms"><div class="xy-shot-view"><figcaption class="xy-shot-top"><span>' + c[1] + '</span><i></i><b>0' + (i + 1) + ' / 04</b></figcaption>' +
          (c[0] === "xy-f-brand" ? '<div class="xy-f-brand-art"><span class="xy-brand-glow"></span><img src="' + c[5] + '" width="' + c[6] + '" height="' + c[7] + '" loading="lazy" decoding="async" alt="' + c[8] + '"><div><b>XIYU</b><span>汐屿 · 给屏幕留一点空白</span></div></div>' : '<img class="xy-real-shot" src="' + c[5] + '" width="' + c[6] + '" height="' + c[7] + '" loading="lazy" decoding="async" alt="' + c[8] + '">') + '</div>' +
          '<figcaption class="xy-shot-copy"><small>' + c[2] + '</small><h3>' + c[3] + '</h3><p>' + c[4] + '</p></figcaption></figure>'
      ).join("") + '</div><p class="xy-f-footnote">截图展示真实视觉；本页其余状态是可交互的网页演绎，并非正在运行的原生程序。</p></div>';
  }

  const TEXT_MAP = {
    /* awards introduction and the last editorial fragments */
    "好产品，值得奖励": "不止一种好看，是懂得何时安静。",
    "五大专项赛道分别设置评选和奖金方案。": "四种恰到好处的在场，一枚安静的小岛。",
    "不止一种好看，是懂得何时安静。": "不止一种好看，是懂得何时安静。",
    "参赛权益": "恰到好处的细节",
    "来自合作伙伴的开发资源与工具支持。": "四个日常瞬间里的用心，一枚恰到好处的桌面小岛。",
    /* value and guide */
    "从报名开始": "从小岛亮起开始",
    "个人或 2–5 人团队均可参加，线上报名参赛。": "免费开源的 Windows 桌面小岛。从第一眼，到每一天的安静陪伴。",
    "报名参赛": "下载安装",
    "支付宝登录，填写参赛信息。暂无完整产品，也可先报名。": "在当前页面点击「获取汐屿」，选择安装版，或解压即用的免安装版。",
    "提交作品": "选择此刻",
    "选择赛道并提交作品信息，接入支付，持续优化产品。": "静息、专注、听歌、待确认。让小岛按你的节奏出现。",
    "公开展示": "靠近一点",
    "作品审核通过后公开展示，可分享给用户体验、交流。": "鼠标移入就展开，移开就收起。需要时靠近，其余时间安静。",
    "参与评选": "继续此刻",
    "参赛作品完成评选后，入围及获奖名单经官方复核后公布。": "它退回屏幕顶端，不抢走注意力。继续你本来在做的事。",
    /* criteria */
    "什么样的产品，更有竞争力？": "安静，也有自己的分量。",
    "从产品体验、支付链路、真实付费与用户反馈，理解评选关注点。": "从出现、进度、收起与确认，理解汐屿真正在乎的四件事。",
    "产品完整度": "克 制", "是否解决真实问题，功能是否完整，用户体验是否流畅。": "只在必要的时候出现。不为了存在感，打断你的节奏。",
    "支付集成度": "真 实", "从发现、使用到付款、交付，整条链路能否顺畅跑通。": "每一条进度都对应真实发生的事。不虚构，也不表演。",
    "商业化表现": "清 晰", "收费方式是否合理，是否获得真实、有效的付费用户。": "该出现时明确，该收起时干脆。信息有来源，状态有交代。",
    "作品影响力": "信 任", "是否获得用户的有效点赞、评论和交流反馈。": "收起时不替你批准操作。把注意力还给用户，把决定留给人。",
    /* rules */
    "参赛规则": "安静的约定",
    "一个账号，代表一个参赛主体。": "小岛属于你的屏幕。",
    "支持个人或 2–5 人团队，团队由报名账号统一管理。报名账号承担参赛及奖励结算责任。": "汐屿把信息收在本地，把选择留给你。静息时不打扰，专注时不催促，收起时不替你做决定。",
    "一次报名，可跨赛道提交作品。": "出现之前，先退后。",
    "每条赛道最多提交10件独立作品，同一作品不得跨赛道重复投稿。": "没有外框的静息面，只保留时间、日期、天气中真正需要的几项。少，不是空缺，是分寸。",
    "先审核，再公开。": "每一条进度，都要诚实。",
    "报名及作品均须通过安全审核后方可生效。审核通过的作品可被公开展示及分享。": "番茄钟沿用小岛内缘的细线，暂停不再倒数；音乐封面保留原色，进度不虚报百分比。",
    "提交原创、可用的作品。": "操作，留在它本来该在的地方。",
    "参赛者应拥有合法权利或授权，并维持作品可用；违规、虚假交易及刷量数据会取消评选资格。": "待确认时，也只亮起中央菱形，标清真实来源。批准的按钮不放进收起层，最后一步永远由人完成。",
    "结果以官方公示为准。": "免费开源，也是一种尊重。",
    "入围及获奖经复核后发布；如有异议，结果申诉在对应结果版本发布后72小时内提出；一般处理决定的通知渠道与起算凭据以确认规则为准。": "汐屿采用 MIT 许可证。字体与第三方组件的许可随项目一并保留，源代码公开，欢迎一起把它做得更安静。",
    "详细参赛规则详见《AI付黑客松活动细则》。": "给屏幕，留一点空白。"
  };

  function rebrandText(root) {
    if (!root) return;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, { acceptNode(n) {
      if (!n.nodeValue || !n.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
      const p = n.parentElement; if (!p || p.closest("script,style,noscript,canvas,svg,textarea")) return NodeFilter.FILTER_REJECT;
      return TEXT_MAP[n.nodeValue.trim()] ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT;
    } });
    const nodes = []; while (walker.nextNode()) nodes.push(walker.currentNode);
    nodes.forEach((n) => { const raw = n.nodeValue, key = raw.trim(), next = TEXT_MAP[key]; n.nodeValue = raw.replace(key, next); });
    root.querySelectorAll("[aria-label]").forEach((el) => { const s = el.getAttribute("aria-label"); if (TEXT_MAP[s]) el.setAttribute("aria-label", TEXT_MAP[s]); });
  }

  function patchEditorialText() {
    ["guide", "selection", "rules"].forEach((id) => { const el = document.getElementById(id); if (el) { el.classList.add("xy-f-editorial"); rebrandText(el); } });
    const schedule = document.getElementById("schedule"); if (schedule) schedule.classList.add("xy-absorbed-original");
    const sel = document.getElementById("selection"); if (sel) { const h = sel.querySelector("h2"); if (h) h.innerHTML = '安静，<em>也有自己的分量。</em>'; }
    const ruleLink = document.querySelector("#rules a"); if (ruleLink) ruleLink.textContent = "给屏幕，留一点空白。";
    ["selection"].forEach(() => {});
    /* Small typographic improvements on the original value headline. */
  }

  function patchBenefits() {
    const sec = document.getElementById("benefits");
    if (!sec) return;
    sec.classList.add("xy-f-benefits-sec");
    sec.classList.remove("xy-absorbed");
    rebrandText(sec);
    const items = [
      ["xy-b-icon-1", "01 / REST & FOCUS", "恰到好处的出现", "静息时收起多余边框，专注时只展示真实剩余，音乐时保留封面原色。需要，才亮起。", "克制", "RESTRAINT"],
      ["xy-b-icon-2", "02 / FOCUS", "25 / 45 分钟的专注", "三种经典番茄钟预设。开始、暂停、继续、重置，每一步都如实记录；休息是另一种完成。", "专注", "TRUE TIMER"],
      ["xy-b-icon-3", "03 / HEALTH", "看得见的健康节奏", "长时间停留时，轻轻提醒你站起来、看向远处、喝一口水。关怀，不必制造焦虑。", "呼吸", "A GENTLE BREATH"],
      ["xy-b-icon-4", "04 / MUSIC", "音乐，原本就好看", "封面保留自己的情绪与颜色，播放进度沿下缘自然走过。不需要虚构一个百分比。", "旋律", "ORIGINAL COVERS"],
      ["xy-b-icon-5", "05 / WEATHER", "天气就在一瞥之间", "当前温度与状态，轻轻收进静息面里。不拖住视线，也不妨碍手头的事。", "一瞥", "A QUIET GLANCE"],
      ["xy-b-icon-6", "06 / ASK", "只在真正需要时等你", "当操作需要确认，中央菱形才亮起，并标明真实来源。收起时，不替你批准任何事。", "确认", "HUMAN IN CONTROL"],
      ["xy-b-icon-7", "07 / SETTINGS", "自由，是留给你的设置", "浅色、深色或跟随系统。音乐、专注、健康提醒、天气与快捷方式，17 页偏好随你打理。", "自在", "17 PAGES · YOURS"],
      ["xy-b-icon-8", "08 / OPEN SOURCE", "轻量、开源、本地优先", "MIT 许可证，支持 Windows 10 / 11 x64。提供安装版与免安装版，当前公开预览 " + RELEASE_VERSION + "。", "汐屿", "MIT · FREE FOREVER"]
    ];
    const cards = sec.querySelectorAll(".partner-benefit-card");
    cards.forEach((card, i) => {
      const d = items[i % items.length];
      card.classList.add("xy-f-benefit");
      card.innerHTML =
        '<div class="xy-benefit-top"><span class="partner-benefit-brand"><span class="xy-benefit-symbol ' + d[0] + '" aria-hidden="true"><i></i></span><span class="xy-benefit-label">' + d[1] + '</span></span><span class="xy-benefit-no">0' + ((i % items.length) + 1) + ' <small>/ 08</small></span></div>' +
        '<div class="xy-benefit-mid"><div class="partner-benefit-copy"><h4>' + d[2] + '</h4><p>' + d[3] + '</p></div></div>' +
        '<div class="xy-benefit-bottom"><span class="partner-benefit-claim"><span class="xy-benefit-word">' + d[4] + '</span><small>' + d[5] + '</small></span><span class="xy-benefit-more" aria-hidden="true">XIYU <i>↗</i></span></div>';
    });
    sec.querySelectorAll(".partner-benefits-access,.partner-benefits-note,.partner-benefits-aside").forEach((el) => { el.style.display = "none"; });
    const note = sec.querySelector(".xy-f-benefits-note");
    if (!note) {
      const wrap = document.createElement("p"); wrap.className = "xy-f-benefits-note";
      wrap.textContent = "设计与体验说明来源：汐屿公开项目与最新公开预览。页面为交互演绎，点击「获取汐屿」选择版本。";
      /* Keep the caption on the reading surface of the pinned stage; the original
         viewport fades its left/right edges for the moving cards. */
      const stageEl = sec.querySelector(".benefits-scroll-stage") || sec;
      stageEl.appendChild(wrap);
    }
  }

  function buildDownloadFinale() {
    if (document.getElementById("download")) return;
    const footerAnchor = document.getElementById("schedule");
    const oldClosing = document.querySelector(".event-closing");
    if (oldClosing) oldClosing.classList.add("xy-absorbed-original");
    const sec = document.createElement("section");
    sec.id = "download";
    sec.className = "xy-f-download";
    sec.setAttribute("aria-labelledby", "xy-download-title");
    sec.innerHTML =
      '<div class="xy-f-download-grid"><div class="xy-dl-copy" data-xy-reveal><div class="xy-f-kicker xy-f-kicker-dark"><i></i><span>TAKE A LITTLE SPACE · 现在，留一点空白</span></div>' +
      '<h2 id="xy-download-title">给屏幕，<em>留一点空白。</em></h2><p class="xy-lead">一枚安静、免费开源的 Windows 桌面小岛。该出现时出现，该安静时安静。</p>' +
      '<div class="xy-dl-actions"><button type="button" class="xy-dl-primary" data-xy-release-open aria-haspopup="dialog" aria-controls="xy-release-dialog"><span>获取汐屿</span><i aria-hidden="true">↓</i></button><a class="xy-dl-second" href="#xiyu-moments"><span>再体验一次四种此刻</span><i aria-hidden="true">↗</i></a></div>' +
      '<div class="xy-dl-chips"><span>Windows 10 / 11 · x64</span><span>免费开源 · MIT</span><span>安装版 / 免安装版</span></div>' +
      '<p class="xy-dl-note">最新公开预览 <b>' + RELEASE_VERSION + '</b> · 未签名预发布。点击「获取汐屿」在此选择版本并查看 SHA-256；附件由汐屿的 GitHub Releases 提供。</p></div>' +
      '<div class="xy-dl-visual" data-xy-reveal style="--d:100ms"><div class="xy-dl-glow"></div><div class="xy-dl-window"><div class="xy-dl-windowbar"><span>XIYU · DESKTOP</span><span>—　□　×</span></div><div class="xy-window-island"><div class="xy-win-ring"><span>25</span></div><div><b>专注</b><small>让思绪，慢慢沉下来。</small></div><div class="xy-win-time">25:00</div></div><div class="xy-dl-caption"><b>此刻，刚刚好。</b><span>WINDOWS 10 / 11 x64</span></div></div><div class="xy-dl-float one"><i></i>四种此刻，一枚小岛</div><div class="xy-dl-float two"><i></i>免费开源 · MIT</div></div></div>';
    const refAnchor = document.querySelector("main > section.event-section:not([id])") || oldClosing;
    if (refAnchor && refAnchor.parentNode) refAnchor.parentNode.insertBefore(sec, refAnchor); else document.body.appendChild(sec);
  }

  function buildFaithfulFooter() {
    if (document.querySelector(".xy-f-footer")) return;
    const ft = document.createElement("footer");
    ft.className = "xy-f-footer";
    ft.setAttribute("aria-label", "汐屿 XIYU 官网页脚");
    ft.innerHTML =
      '<div class="xy-footer-front"><div class="xy-footer-orb"></div><span class="xy-footer-word">XIYU</span><div class="xy-footer-tag"><i>✦</i><span>给屏幕，留一点空白。</span><i>✦</i></div></div>' +
      '<div class="xy-footer-main"><a class="xy-footer-brand" href="#top" aria-label="汐屿首页">' + lockup("") + '<p>汐屿是一款安静、免费开源的 Windows 桌面灵动岛。静息、专注、听歌、待确认的事，在该出现时出现。</p></a>' +
      '<div class="xy-footer-cols"><div><h3>探索 XIYU</h3><a href="#value">为什么是汐屿</a><a href="#xiyu-moments">四种此刻</a><a href="#showcase">官方真实界面</a><a href="#guide">如何开始</a></div><div><h3>设计与原则</h3><a href="#leaderboard">八条设计笔记</a><a href="#selection">四件在乎的事</a><a href="#rules">安静的约定</a><a href="#download">下载汐屿</a></div><div><h3>产品资料</h3><span>公开预览 ' + RELEASE_VERSION + '</span><span>Windows 10 / 11 · x64</span><span>MIT Open Source</span><span>安装版 · 免安装版</span></div></div></div>' +
      '<div class="xy-footer-legal"><span>© 2026 XIYU · 汐屿　/　免费开源，安静地住在屏幕顶端。</span><span>汐屿官网 · 字体与第三方组件的许可信息随项目保留。</span></div>';
    const anchor = document.querySelector(".footerScrollShell") || document.querySelector(".siteLegalFooter") || document.querySelector("footer");
    if (anchor && anchor.parentNode) anchor.parentNode.insertBefore(ft, anchor.nextSibling); else document.body.appendChild(ft);
  }

  function buildFaithfulRail() {
    if (document.querySelector(".xy-f-rail")) return;
    const rail = document.createElement("aside");
    rail.className = "xy-f-rail";
    rail.setAttribute("aria-label", "汐屿页面导航");
    const items = [["value", "01", "特点"], ["xiyu-moments", "02", "此刻"], ["leaderboard", "03", "笔记"], ["showcase", "04", "实拍"], ["guide", "05", "细节"], ["download", "06", "下载"]];
    rail.innerHTML = '<a class="xy-rail-brand" href="#top"><strong>XIYU</strong><span>2026</span></a><div class="xy-rail-list">' + items.map((it) => '<a href="#' + it[0] + '" data-rail="' + it[0] + '"><span>' + it[1] + '</span>' + it[2] + '</a>').join("") + '</div>';
    document.body.appendChild(rail);
    const links = Array.from(rail.querySelectorAll("[data-rail]"));
    const setActive = (id) => links.forEach((l) => { l.classList.toggle("is-active", l.dataset.rail === id); if (l.dataset.rail === id) l.setAttribute("aria-current", "location"); else l.removeAttribute("aria-current"); });
    /* The only pale stage in the dark composition spans the pinned product cards.
       Switch the original floating header to a warm translucent reading surface
       while that stage is under it, and restore the graphite glass afterwards. */
    const syncHeaderTone = () => {
      const header = document.querySelector(".payathon-site-header");
      const paleStage = document.getElementById("benefits");
      if (!header || !paleStage) return;
      const r = paleStage.getBoundingClientRect();
      /* Only use warm ink while the pale surface actually covers the complete
         header. At its boundary with the dark download film, use graphite glass. */
      const headerBottom = Math.max(header.offsetHeight, 1);
      header.classList.toggle("is-light-nav", r.top <= headerBottom - 1 && r.bottom >= headerBottom - 1);
    };
    let ticking = false;
    const syncRail = () => {
      ticking = false;
      const probe = window.innerHeight * 0.38;
      let current = items[0][0];
      items.forEach((it) => { const el = document.getElementById(it[0]); if (el && el.getBoundingClientRect().top <= probe) current = it[0]; });
      setActive(current);
      syncHeaderTone();
    };
    const requestSync = () => { if (!ticking) { ticking = true; requestAnimationFrame(syncRail); } };
    window.addEventListener("scroll", requestSync, { passive: true });
    window.addEventListener("resize", requestSync, { passive: true });
    /* Let the first frame paint before measuring section positions. */
    requestAnimationFrame(syncRail);
    links.forEach((l) => l.addEventListener("click", () => setActive(l.dataset.rail)));
  }

  function setupFaithfulReveal() {
    const list = document.querySelectorAll("[data-xy-reveal]");
    if (!("IntersectionObserver" in window) || reduced.matches) { list.forEach((el) => el.classList.add("xy-in")); return; }
    const io = new IntersectionObserver((entries, obs) => { entries.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("xy-in"); obs.unobserve(e.target); } }); }, { rootMargin: "0px 0px -8% 0px", threshold: 0.08 });
    list.forEach((el) => io.observe(el));
  }

  function cleanLegacyMetadata() {
    /* The archived presentation shell carried analytics attributes and a scraper
       robots policy. They are not part of the new official site. */
    Array.from(document.querySelectorAll("meta")).filter((n) => /^(data-|yuyan|bm_sprint|robots$)/i.test(n.getAttribute("name") || "")).forEach((n) => n.remove());
    let robots = document.querySelector('meta[name="robots"]'); if (!robots) { robots = document.createElement("meta"); robots.name = "robots"; document.head.appendChild(robots); } if (robots.content !== "index, follow") robots.content = "index, follow";
    const theme = document.querySelector('meta[name="theme-color"]'); if (theme && theme.content !== "#0c0a0b") theme.content = "#0c0a0b";
    const ogLocale = document.querySelector('meta[property="og:locale"]'); if (!ogLocale) { const m = document.createElement("meta"); m.setAttribute("property", "og:locale"); m.content = "zh_CN"; document.head.appendChild(m); }
    document.querySelectorAll("html,body").forEach((el) => { for (const a of Array.from(el.attributes)) { if (/^(data-aspm|data-biz|data-yuyan)/i.test(a.name)) el.removeAttribute(a.name); } });
  }

  function refreshFaithfulState() {
    /* Original modules lazily project some text. Re-apply idempotent copy once they have painted. */
    patchHeader();
    cleanLegacyMetadata();
    rebrandText(document.getElementById("value"));
  }

  let legacyScenesStarted = false;
  async function loadLegacyScenes() {
    /* The three-dimensional medals, ASCII creatures and pinned product
       carousel are progressive enhancements. Their original modules stay in
       document order, but load only after the branded composition has had a
       chance to paint. This removes eager module work from first paint. */
    if (legacyScenesStarted) return;
    legacyScenesStarted = true;
    const nodes = Array.from(document.querySelectorAll('script[type="text/x-xiyu-module"]'));
    let outcome = "ready";
    for (const node of nodes) {
      const src = node.getAttribute("src");
      if (!src) continue;
      try { await import(src); }
      catch (error) { outcome = "error"; console.error("XIYU scene module failed: " + src, error); }
    }
    document.documentElement.dataset.xiyuEnhanced = outcome;
    window.dispatchEvent(new CustomEvent("xiyu:enhanced", { detail: { status: outcome, modules: nodes.length } }));
  }

  function bootFaithful() {
    /* Yield once so the inline dark curtain gets a paint opportunity before
       we rebuild the archived DOM. Called by the immediate inline wrapper
       and by the DOMContentLoaded fallback; beginFaithfulBoot is idempotent. */
    requestAnimationFrame(() => setTimeout(beginFaithfulBoot, 0));
  }

  function beginFaithfulBoot() {
    if (document.documentElement.dataset.xiyuBooted) return;
    patchDocument();
    cleanLegacyMetadata();
    patchHeader();
    patchHero();
    patchRaceBand();
    buildMoments();
    patchValueCopy();
    patchMedals();
    patchLeaderboard();
    patchGallery();
    patchEditorialText();
    patchBenefits();
    buildDownloadFinale();
    const dialog = buildReleaseDialog();
    if (dialog) setupReleaseDialog();
    buildFaithfulFooter();
    buildFaithfulRail();
    setupFaithfulReveal();
    if (!legacyScenesStarted) requestAnimationFrame(() => setTimeout(loadLegacyScenes, 0));
    /* Reveal only after the stock document has been rebranded and rebuilt. The
       inline critical curtain in index.html covers this script's download and
       execution window, so no pre-write Payathon frame can reach the screen. */
    document.documentElement.dataset.xiyuBooted = "true";
    if (dialog && !dialog.open) { /* dialog is native modal; never force-open on load. */ }
    setTimeout(refreshFaithfulState, 1300);
    setTimeout(() => patchHeader(), 2800);
    /* The archived theme helper can repaint theme-color when its late scripts
       arrive. Keep our document identity stable for crawlers and browser chrome. */
    setInterval(cleanLegacyMetadata, 1200);
  }

  /* The official page embeds this layer at the end of <body> so branding never
     depends on a separate network fetch. The wrapper calls bootFaithful as soon
     as the final inline script is parsed; DCL remains the fallback. */
  window.xiyuBootNow = bootFaithful;
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", bootFaithful, { once: true });
  else bootFaithful();

})();
