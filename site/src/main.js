import "./styles.css";
import "./motion.css";
import { initMotion } from "./motion.js";
import { initReleases } from "./releases.js";
import { IDLE_RUN, IDLE_STEADY } from "./idle-data.js";

const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));
const pad = (value) => String(value).padStart(2, "0");
const clockText = (seconds) => `${pad(Math.floor(seconds / 60))}:${pad(seconds % 60)}`;
const motion = initMotion();
initReleases();

/* Header stays quiet until the page has moved. */
(() => {
  const header = $("#site-header");
  if (!header) return;
  let scheduled = false;
  const paint = () => {
    scheduled = false;
    header.classList.toggle("is-scrolled", window.scrollY > 22);
  };
  const schedule = () => {
    if (scheduled) return;
    scheduled = true;
    window.requestAnimationFrame(paint);
  };
  window.addEventListener("scroll", schedule, { passive: true });
  paint();
})();

/* Real local clocks. Weather is explicitly labelled as a demonstration. */
const heroDate = $("#hero-date");
const heroClock = $("#rest-time");
const sceneClock = $("#scene-time");
const weekdays = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
let lastMinute = "";

function paintClocks() {
  const now = new Date();
  if (heroDate) {
    heroDate.textContent = `${now.getMonth() + 1}月${now.getDate()}日 · ${weekdays[now.getDay()]}`;
  }
  const minute = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}T${pad(now.getHours())}:${pad(now.getMinutes())}`;
  if (minute === lastMinute) return;
  lastMinute = minute;
  const text = `${pad(now.getHours())}:${pad(now.getMinutes())}`;
  for (const clock of [heroClock, sceneClock]) {
    if (!clock) continue;
    clock.textContent = text;
    clock.setAttribute("datetime", minute);
  }
}

paintClocks();
window.setInterval(paintClocks, 1000);

const islandStatus = $("#island-status");
function announce(message) {
  if (!islandStatus) return;
  if (islandStatus.textContent === message) {
    islandStatus.textContent = "";
    window.setTimeout(() => {
      islandStatus.textContent = message;
    }, 30);
    return;
  }
  islandStatus.textContent = message;
}

/* ————————————————————————————————————
   Hero demo · focus
   This is a real countdown in the page, not a looping video or mock graph.
   ———————————————————————————————————— */
const FOCUS_CIRCUMFERENCE = 2 * Math.PI * 75;
const FOCUS_DEFAULT_MESSAGE = "一次，只做好一件事。";
const focus = {
  durationSeconds: 25 * 60,
  remainingMs: 25 * 60 * 1000,
  endAt: 0,
  running: false,
  completed: false,
};

const focusRing = $("#focus-ring");
const focusTime = $("#focus-time");
const focusMessage = $("#focus-message");
const focusPrimary = $("#focus-primary");
const focusPrimaryLabel = $("#focus-primary-label");
const focusResetButton = $("#focus-reset");
const focusDurationButtons = $$("[data-duration]", $(".focus-durations"));
let focusTicker = 0;
let musicTicker = 0;

function focusMeter() {
  const seconds = focus.completed ? 0 : Math.ceil(Math.max(0, focus.remainingMs) / 1000);
  const text = clockText(seconds);
  if (focusTime.textContent !== text) focusTime.textContent = text;
  const progress = focus.completed ? 0 : Math.min(1, Math.max(0, focus.remainingMs / (focus.durationSeconds * 1000)));
  focusRing.style.strokeDashoffset = String(FOCUS_CIRCUMFERENCE * (1 - progress));
}

function paintFocus() {
  focusMeter();
  focusPrimary.classList.toggle("is-running", focus.running);
  if (focus.running) {
    focusPrimaryLabel.textContent = "暂停";
    focusPrimary.setAttribute("aria-label", "暂停专注");
    focusMessage.textContent = "已经开始了，慢慢来。";
  } else if (focus.completed) {
    focusPrimaryLabel.textContent = "再来一轮";
    focusPrimary.setAttribute("aria-label", "重新开始专注");
    focusMessage.textContent = "这一轮完成了，起身舒一口气。";
  } else if (focus.remainingMs < focus.durationSeconds * 1000) {
    focusPrimaryLabel.textContent = "继续";
    focusPrimary.setAttribute("aria-label", "继续专注");
    focusMessage.textContent = "停在这里，等你回来。";
  } else {
    focusPrimaryLabel.textContent = "开始";
    focusPrimary.setAttribute("aria-label", "开始专注");
    focusMessage.textContent = FOCUS_DEFAULT_MESSAGE;
  }
  const minutes = Math.round(focus.durationSeconds / 60);
  for (const button of focusDurationButtons) {
    button.setAttribute("aria-pressed", String(Number(button.dataset.duration) === minutes));
  }
  motion.focusChanged({ running: focus.running, completed: focus.completed });
}

function startAnimations() {
  if (!focusTicker) {
    focusTicker = window.setInterval(animationTick, 100);
  }
}

function stopAnimations() {
  if (focusTicker) {
    window.clearInterval(focusTicker);
    focusTicker = 0;
  }
}

function startFocus() {
  if (focus.running) return;
  if (focus.completed || focus.remainingMs <= 0) {
    focus.remainingMs = focus.durationSeconds * 1000;
    focus.completed = false;
  }
  focus.endAt = performance.now() + focus.remainingMs;
  focus.running = true;
  paintFocus();
  startAnimations();
  announce("专注计时已开始。");
}

function pauseFocus(shouldAnnounce = true) {
  if (!focus.running) return;
  focus.remainingMs = Math.max(0, focus.endAt - performance.now());
  focus.running = false;
  paintFocus();
  if (shouldAnnounce) announce("专注计时已暂停。");
}

function resetFocus(shouldAnnounce = true) {
  focus.running = false;
  focus.completed = false;
  focus.remainingMs = focus.durationSeconds * 1000;
  paintFocus();
  if (shouldAnnounce) announce(`专注计时已重置为 ${Math.round(focus.durationSeconds / 60)} 分钟。`);
  if (!music.running) stopAnimations();
}

function chooseFocusDuration(minutes) {
  const wasRunning = focus.running;
  focus.running = false;
  focus.completed = false;
  focus.durationSeconds = minutes * 60;
  focus.remainingMs = focus.durationSeconds * 1000;
  focus.endAt = 0;
  paintFocus();
  if (!music.running) stopAnimations();
  announce(`专注时长已设为 ${minutes} 分钟${wasRunning ? "，计时已暂停" : ""}。`);
}

focusPrimary.addEventListener("click", () => {
  if (focus.running) {
    pauseFocus();
  } else {
    startFocus();
  }
});

focusResetButton.addEventListener("click", () => resetFocus());

for (const button of focusDurationButtons) {
  button.addEventListener("click", () => {
    const minutes = Number(button.dataset.duration);
    if (!Number.isFinite(minutes) || minutes <= 0) return;
    chooseFocusDuration(minutes);
  });
}

/* ————————————————————————————————————
   Hero demo · music
   A silent, trustworthy progress demonstration: no audio and no invented metadata.
   ———————————————————————————————————— */
const MUSIC_DURATION_SECONDS = 228;
const music = {
  elapsedMs: 0,
  endAt: 0,
  running: false,
  finished: false,
};
const musicPrimary = $("#music-primary");
const musicPrimaryLabel = $("#music-primary-label");
const musicResetButton = $("#music-reset");
const musicState = $("#music-state");
const musicFill = $("#music-fill");
const musicTrackEl = $("#music-track");
const musicClock = $("#music-clock");
const musicCoverShell = $(".panel-music .cover-shell");

function paintMusic() {
  const totalMs = MUSIC_DURATION_SECONDS * 1000;
  const elapsedMs = Math.min(totalMs, Math.max(0, music.elapsedMs));
  const elapsedSeconds = Math.min(MUSIC_DURATION_SECONDS, Math.floor(elapsedMs / 1000));
  const progress = elapsedMs / totalMs;
  const percent = (progress * 100).toFixed(2);
  musicFill.style.width = `${percent}%`;
  musicCoverShell.style.setProperty("--music-progress", `${percent}%`);
  musicTrackEl.setAttribute("aria-valuenow", String(elapsedSeconds));
  musicTrackEl.setAttribute("aria-valuetext", `${clockText(elapsedSeconds)} / ${clockText(MUSIC_DURATION_SECONDS)}`);
  musicClock.textContent = `${clockText(elapsedSeconds)} / ${clockText(MUSIC_DURATION_SECONDS)}`;
  musicPrimary.classList.toggle("is-playing", music.running);
  if (music.running) {
    musicState.textContent = "播放中";
    musicPrimaryLabel.textContent = "暂停";
    musicPrimary.setAttribute("aria-label", "暂停进度演示");
  } else if (music.finished) {
    musicState.textContent = "播放结束";
    musicPrimaryLabel.textContent = "重播";
    musicPrimary.setAttribute("aria-label", "重新播放进度演示");
  } else if (elapsedMs > 0) {
    musicState.textContent = "已暂停";
    musicPrimaryLabel.textContent = "继续";
    musicPrimary.setAttribute("aria-label", "继续进度演示");
  } else {
    musicState.textContent = "已暂停";
    musicPrimaryLabel.textContent = "播放";
    musicPrimary.setAttribute("aria-label", "播放进度演示");
  }
  motion.musicChanged({ playing: music.running, finished: music.finished });
}

function startMusic() {
  if (music.running) return;
  if (music.finished || music.elapsedMs >= MUSIC_DURATION_SECONDS * 1000) {
    music.elapsedMs = 0;
    music.finished = false;
  }
  music.endAt = performance.now() + MUSIC_DURATION_SECONDS * 1000 - music.elapsedMs;
  music.running = true;
  paintMusic();
  startAnimations();
  announce("音乐进度演示已开始，仅演示画面与进度，不播放声音。");
}

function pauseMusic(shouldAnnounce = true) {
  if (!music.running) return;
  music.elapsedMs = Math.min(
    MUSIC_DURATION_SECONDS * 1000,
    Math.max(0, MUSIC_DURATION_SECONDS * 1000 - (music.endAt - performance.now())),
  );
  music.running = false;
  paintMusic();
  if (shouldAnnounce) announce("音乐进度演示已暂停。");
  if (!focus.running) stopAnimations();
}

function resetMusic(shouldAnnounce = true) {
  music.running = false;
  music.finished = false;
  music.elapsedMs = 0;
  music.endAt = 0;
  paintMusic();
  if (shouldAnnounce) announce("演示进度已回到开头。");
  if (!focus.running) stopAnimations();
}

musicPrimary.addEventListener("click", () => {
  if (music.running) {
    pauseMusic();
  } else {
    startMusic();
  }
});

musicResetButton.addEventListener("click", () => resetMusic());

function animationTick() {
  const now = performance.now();
  if (focus.running) {
    const remaining = focus.endAt - now;
    if (remaining <= 0) {
      focus.remainingMs = 0;
      focus.running = false;
      focus.completed = true;
      paintFocus();
      announce("专注完成。起身活动一下吧。");
    } else {
      focus.remainingMs = remaining;
      focusMeter();
    }
  }
  if (music.running) {
    const totalMs = MUSIC_DURATION_SECONDS * 1000;
    const elapsedMs = totalMs - Math.max(0, music.endAt - now);
    if (elapsedMs >= totalMs) {
      music.elapsedMs = totalMs;
      music.running = false;
      music.finished = true;
      paintMusic();
      announce("演示曲目播放结束。");
    } else {
      music.elapsedMs = Math.max(0, elapsedMs);
      paintMusic();
    }
  }
  if (!focus.running && !music.running) stopAnimations();
}

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    paintClocks();
    animationTick();
  }
});

paintFocus();
paintMusic();

/* ————————————————————————————————————
   Four states · accessible tabs and keyboard navigation
   ———————————————————————————————————— */
const tablist = $(".state-switch");
const tabs = $$('[role="tab"]', tablist);
const statePanels = [focusPrimary.closest(".island-panel"), $("#panel-music"), $("#panel-agent"), $("#panel-rest")];
const islandWindow = $("#island-window");
const modeNames = { focus: "专注", music: "音乐", agent: "待确认", rest: "静息" };
let activeMode = "focus";

function activateMode(mode, { focusTab = false, shouldAnnounce = true } = {}) {
  if (!(mode in modeNames) || !islandWindow) return;
  const changed = mode !== activeMode;
  let paused = "";
  if (changed) {
    if (activeMode === "focus" && focus.running) {
      pauseFocus(false);
      paused = "专注计时";
    }
    if (activeMode === "music" && music.running) {
      pauseMusic(false);
      paused = paused ? `${paused}和音乐进度` : "音乐进度";
    }
  }
  activeMode = mode;
  islandWindow.dataset.mode = mode;
  for (const tab of tabs) {
    const selected = tab.id === `tab-${mode}`;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
    if (selected && focusTab) tab.focus();
  }
  for (const panel of statePanels) {
    if (!panel) continue;
    panel.hidden = panel.id !== `panel-${mode}`;
  }
  if (changed && shouldAnnounce) {
    announce(`已切换到${modeNames[mode]}演示。${paused ? `${paused}已暂停。` : ""}`);
  }
  if (changed) motion.modeChanged(mode);
}

tablist.addEventListener("click", (event) => {
  const tab = event.target.closest('[role="tab"]');
  if (!tab) return;
  activateMode(tab.id.replace("tab-", ""));
});

tablist.addEventListener("keydown", (event) => {
  const current = event.target.closest('[role="tab"]');
  if (!current) return;
  const index = tabs.indexOf(current);
  if (index < 0) return;
  let next = index;
  if (event.key === "ArrowRight") next = (index + 1) % tabs.length;
  else if (event.key === "ArrowLeft") next = (index - 1 + tabs.length) % tabs.length;
  else if (event.key === "Home") next = 0;
  else if (event.key === "End") next = tabs.length - 1;
  else return;
  event.preventDefault();
  activateMode(tabs[next].id.replace("tab-", ""), { focusTab: true });
});

activateMode("focus", { shouldAnnounce: false });

/* ————————————————————————————————————
   Measured quiet · the plot is drawn from the 173 steady intervals in the CSV.
   No smoothing, no random points, no decorative interpolation.
   ———————————————————————————————————— */
function drawIdleChart() {
  const svg = $("#idle-chart");
  if (!svg || !IDLE_STEADY.length) return;
  const NS = "http://www.w3.org/2000/svg";
  const add = (tag, attrs = {}, parent = svg) => {
    const node = document.createElementNS(NS, tag);
    for (const [key, value] of Object.entries(attrs)) node.setAttribute(key, String(value));
    parent.appendChild(node);
    return node;
  };

  const W = 760;
  const TOP = 12;
  const BOTTOM = 270;
  const LEFT = 3;
  const RIGHT = 757;
  const Y_MAX = 12;
  const xAt = (elapsed) => LEFT + ((elapsed - IDLE_STEADY[0][0]) / (IDLE_STEADY.at(-1)[0] - IDLE_STEADY[0][0])) * (RIGHT - LEFT);
  const yAt = (cpu) => BOTTOM - (cpu / Y_MAX) * (BOTTOM - TOP);

  const defs = add("defs");
  const gradient = add("linearGradient", { id: "idle-wash", x1: "0", y1: "0", x2: "0", y2: "1" }, defs);
  add("stop", { offset: "0", "stop-color": "#ffe188", "stop-opacity": "0.27" }, gradient);
  add("stop", { offset: "0.7", "stop-color": "#ffe188", "stop-opacity": "0.07" }, gradient);
  add("stop", { offset: "1", "stop-color": "#ffe188", "stop-opacity": "0" }, gradient);

  const grid = add("g", { "aria-hidden": "true" });
  for (let value = 0; value <= Y_MAX; value += 2) {
    add("line", { x1: LEFT, y1: yAt(value), x2: RIGHT, y2: yAt(value), class: "chart-grid" }, grid);
  }
  for (const fraction of [0, 0.25, 0.5, 0.75, 1]) {
    const x = LEFT + fraction * (RIGHT - LEFT);
    add("line", { x1: x, y1: TOP, x2: x, y2: BOTTOM, class: "chart-vgrid" }, grid);
  }

  const points = IDLE_STEADY.map(([elapsed, cpu]) => [xAt(elapsed), yAt(cpu)]);
  const line = points.map(([x, y], index) => `${index === 0 ? "M" : "L"}${x.toFixed(2)} ${y.toFixed(2)}`).join(" ");
  add("path", {
    d: `${line} L${points.at(-1)[0].toFixed(2)} ${BOTTOM} L${points[0][0].toFixed(2)} ${BOTTOM} Z`,
    fill: "url(#idle-wash)",
    class: "chart-area",
    "aria-hidden": "true",
  });
  add("line", {
    x1: LEFT,
    y1: yAt(IDLE_RUN.meanCpu),
    x2: RIGHT,
    y2: yAt(IDLE_RUN.meanCpu),
    class: "chart-mean",
    "aria-hidden": "true",
  });
  add("path", { d: line, class: "chart-line", pathLength: 1, "aria-hidden": "true" });
  const last = points.at(-1);
  add("circle", { cx: last[0], cy: last[1], r: 3.7, class: "chart-end-dot", "aria-hidden": "true" });
  motion.chartReady();
}

drawIdleChart();
