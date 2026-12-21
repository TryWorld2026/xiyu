(function () {
  const PAGE_EXPOSURE_CODE = 1001;

  function normalizeLogText(value) {
    return String(value ?? "")
      .replace(/\s+/g, " ")
      .trim()
      .slice(0, 200);
  }

  function reportPageExposure(monitor) {
    if (window.__aipayOfficialPageExposureReported) return;
    if (!monitor || typeof monitor.log !== "function") return;

    window.__aipayOfficialPageExposureReported = true;
    const report = () => {
      try {
        window.yuyanMonitor.log({
          code: PAGE_EXPOSURE_CODE,
          msg: "page_exposure",
          d1: normalizeLogText(window.location.pathname || "/"),
          d2: normalizeLogText(document.title || ""),
        });
      } catch {}
    };
    window.__aipayMonitorContext.accountReady.then(report, report);
  }

  function initPageExposure() {
    if (window.__aipayOfficialPageExposureReported) return;
    window.__aipayMonitorContext.getYuyanMonitor().then(reportPageExposure).catch(() => {});
  }

  document.addEventListener("DOMContentLoaded", initPageExposure, { once: true });
})();
