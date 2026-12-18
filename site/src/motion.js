/*
 * Xiyu · motion direction
 *
 * The page is complete without this file. Everything here is an enhancement:
 * reveal choreography for editorial sections, ambient loops for CSS illustrations,
 * and state-driven feedback for the two tiny interactive demos.
 *
 * No timers drive decoration. CSS owns every loop so the compositor can idle it
 * off-screen, and the reduced-motion preference wins immediately, even mid-count.
 */

const $ = (selector, root = document) => root.querySelector(selector);
const $$ = (selector, root = document) => Array.from(root.querySelectorAll(selector));

export function initMotion() {
  const root = document.documentElement;
  const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
  let enabled = !preference.matches;

  const api = {
    focusChanged() {},
    musicChanged() {},
    modeChanged() {},
    chartReady() {},
  };

  if (!("IntersectionObserver" in window) || typeof window.requestAnimationFrame !== "function") {
    return api;
  }

  const windowEl = $("#island-window");
  const measured = $("#measured");
  const chart = $("#idle-chart");
  const statStrong = $(".headline-stat .stat-big strong");
  const statOriginal = statStrong ? statStrong.textContent : "";
  const revealEls = [];

  function register(el, kind, delay = 0) {
    if (!el || el.dataset.motion) return;
    el.dataset.motion = kind;
    if (delay > 0) el.dataset.motionDelay = String(delay);
    revealEls.push(el);
  }

  function registerAll(selector, kind, base = 0, step = 0) {
    $$(selector).forEach((el, index) => register(el, kind, base + index * step));
  }

  /* ── Editorial reveal roles ───────────────────────────────────────────── */

  // Quiet signposts enter before the typography they introduce.
  registerAll(".section-mark, .chapter-label, .download-kicker", "mark");

  // Every content headline is a single, readable editorial gesture.
  $$(
    "#promise-title, #moments-title, #focus-title, #music-title, #agent-title, #rest-title, #evidence-title, #measured-title, #download-title",
  ).forEach((el) => register(el, "headline", 70));

  // A quiet promise.
  register($("#quiet .promise-aside"), "copy", 190);
  registerAll("#quiet .promise-item", "item", 260, 110);

  // A day, in four small moments.
  register($("#moments .moments-note"), "copy", 200);

  register($(".chapter--focus .chapter-body"), "copy", 180);
  registerAll(".focus-facts > div", "item", 280, 85);
  register($(".chapter--focus .focus-poster"), "poster-focus", 190);
  register($(".chapter--focus .art-note"), "note", 470);

  register($(".chapter--music .chapter-body"), "copy", 180);
  register($(".chapter--music .honest-note"), "copy", 280);
  register($(".chapter--music .music-poster"), "poster-music", 140);
  register($(".chapter--music .art-note"), "note", 420);

  register($(".chapter--agent .agent-intro"), "copy", 180);
  register($(".chapter--agent .agent-art"), "art-agent", 200);
  register($(".chapter--agent .agent-foot"), "copy", 320);

  register($(".chapter--rest .rest-copy"), "copy", 180);
  register($(".chapter--rest .rest-scene"), "scene-rest", 190);

  // Three unretouched captures: focus first, then a tall settings beat,
  // then the tiny resting note.
  register($(".evidence-head > p"), "copy", 170);
  register($(".shot--focus"), "card-focus", 100);
  register($(".shot--settings"), "card-settings", 210);
  register($(".shot--rest"), "card-rest", 310);
  register($(".evidence-small"), "copy", 360);

  // Evidence ledger.
  register($(".measured-head > p"), "copy", 170);
  register($(".chart-card"), "chart-card", 100);
  register($(".headline-stat"), "stat-main", 170);
  registerAll(".stat-list > div", "item", 250, 90);
  register($(".measured-foot"), "copy", 180);

  // Closing invitation.
  register($(".download-lede"), "copy", 150);
  register($(".download-actions"), "actions", 230);
  register($(".download-fine"), "copy", 310);
  register($(".site-footer"), "copy", 140);

  const revealObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        const el = entry.target;
        revealObserver.unobserve(el);
        const delay = enabled ? Number(el.dataset.motionDelay || 0) : 0;
        if (delay > 0) {
          window.setTimeout(() => el.classList.add("is-revealed"), delay);
        } else {
          el.classList.add("is-revealed");
        }
      }
    },
    { threshold: 0.06, rootMargin: "0px 0px -6% 0px" },
  );
  revealEls.forEach((el) => revealObserver.observe(el));

  /* ── Live scenes: ambient loops breathe only while visible ─────────────── */

  let measuredVisible = false;
  let drawn = false;

  const sceneObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const el = entry.target;
        el.classList.toggle("is-live", entry.isIntersecting);
        if (el === measured) {
          measuredVisible = entry.isIntersecting;
          if (measuredVisible) ensureChartDrawn();
        }
      }
    },
    // Do not run a scene while it is hidden behind the fixed masthead or
    // below the fold. Only the part actually visible to the reader counts.
    { threshold: 0.06, rootMargin: "-84px 0px -5% 0px" },
  );
  $$(".hero, .chapter, .evidence, .measured, .download").forEach((el) => sceneObserver.observe(el));

  /* ── Measured quiet: draw the real CSV once and count to its real mean ─── */

  let countTimeout = 0;
  let countFrame = 0;
  let countStarted = false;

  function ensureChartDrawn() {
    if (!measuredVisible || drawn || !chart) return;
    drawn = true;
    chart.classList.add("is-drawn");
    startCounter();
  }

  function startCounter() {
    if (countStarted || !statStrong || statOriginal !== "2.965") return;
    countStarted = true;
    if (!enabled) return;

    countTimeout = window.setTimeout(() => {
      if (!enabled) return;
      const duration = 1780;
      let startedAt = 0;
      const step = (now) => {
        if (!enabled) {
          statStrong.textContent = statOriginal;
          return;
        }
        if (!startedAt) startedAt = now;
        const progress = Math.min(1, (now - startedAt) / duration);
        const eased = 1 - Math.pow(1 - progress, 3);
        statStrong.textContent = progress < 1 ? (2.965 * eased).toFixed(3) : statOriginal;
        if (progress < 1) countFrame = window.requestAnimationFrame(step);
      };
      statStrong.textContent = "0.000";
      countFrame = window.requestAnimationFrame(step);
    }, 420);
  }

  api.chartReady = () => {
    if (!chart) return;
    chart.classList.add("is-chart-ready");
    ensureChartDrawn();
  };

  /* ── Live demo feedback ───────────────────────────────────────────────── */

  api.focusChanged = ({ running = false, completed = false } = {}) => {
    if (!windowEl) return;
    windowEl.classList.toggle("is-focus-running", Boolean(running));
    windowEl.classList.toggle("is-focus-complete", Boolean(completed));
  };

  api.musicChanged = ({ playing = false, finished = false } = {}) => {
    if (windowEl) {
      windowEl.classList.toggle("is-music-playing", Boolean(playing));
      windowEl.classList.toggle("is-music-finished", Boolean(finished));
    }
    const panel = $("#panel-music");
    if (panel) panel.classList.toggle("is-playing", Boolean(playing));
  };

  let modeTimer = 0;
  api.modeChanged = (mode) => {
    if (!enabled || !windowEl) return;
    const panel = $(`#panel-${mode}`);
    windowEl.classList.remove("is-morphing");
    $$(".island-panel").forEach((item) => item.classList.remove("is-entering"));

    // Restart the squash-and-settle if someone flips tabs very quickly.
    void windowEl.getBoundingClientRect();
    windowEl.classList.add("is-morphing");
    if (panel) panel.classList.add("is-entering");

    window.clearTimeout(modeTimer);
    modeTimer = window.setTimeout(() => {
      windowEl.classList.remove("is-morphing");
      $$(".island-panel").forEach((item) => item.classList.remove("is-entering"));
    }, 780);
  };

  /* ── Preference changes take effect immediately, including mid-animation ─ */

  const onPreferenceChange = (event) => {
    enabled = !event.matches;
    root.classList.toggle("motion-ready", enabled);
    if (!enabled) {
      window.clearTimeout(modeTimer);
      windowEl?.classList.remove("is-morphing");
      $$(".island-panel").forEach((item) => item.classList.remove("is-entering"));
      if (countTimeout) window.clearTimeout(countTimeout);
      if (countFrame) window.cancelAnimationFrame(countFrame);
      if (statStrong) statStrong.textContent = statOriginal;
    }
  };
  if (typeof preference.addEventListener === "function") {
    preference.addEventListener("change", onPreferenceChange);
  }

  if (enabled) root.classList.add("motion-ready");
  return api;
}
