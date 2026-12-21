/* Payathon 2026 offline preview runtime.
 * Runs before the original Astro bundles. It does not change any animation,
 * layout, WebGL shader or interaction code: it only serves captured public
 * read-only API fixtures locally and suppresses live analytics / login calls.
 */
(function () {
  'use strict';
  var CFG = window.__PAYATHON_OFFLINE__ || (window.__PAYATHON_OFFLINE__ = {});
  CFG.stats = { fixtureHits: 0, telemetryIntercepts: 0, blockedExternalNavigations: 0, blockedInternalNavigations: 0, blockedAccountActions: 0 };
  var nativeFetch = typeof window.fetch === 'function' ? window.fetch.bind(window) : null;
  var REMOTE_TELEMETRY = ['collect.alipay.com', 'tracert.alipay.com', 'ur.alipay.com', 'dataservice.alipayobjects.com', 'gm.mmstat.com', 'logapi.alipay.com'];
  var API_HOSTS = ['aipayapi.alipay.com', 'aipayapi-pre.alipay.com'];

  function jsonResponse(data, status) {
    CFG.stats.fixtureHits += 1;
    return new Response(JSON.stringify(data), {
      status: status || 200,
      headers: { 'Content-Type': 'application/json;charset=UTF-8', 'X-Payathon-Offline': 'fixture' }
    });
  }

  function isRemote(u) { return u.origin !== location.origin; }
  function hostOf(u) { return String(u.hostname || '').toLowerCase(); }
  function isTelemetryHost(u) { return REMOTE_TELEMETRY.indexOf(hostOf(u)) !== -1; }

  function offlineApiResponse(u) {
    var host = hostOf(u);
    var exact = CFG.fixtures && (CFG.fixtures[u.href] || CFG.fixtures[u.href.replace('aipayapi-pre.alipay.com', 'aipayapi.alipay.com')]);
    if (API_HOSTS.indexOf(host) !== -1 || (u.origin === location.origin && (u.pathname === '/login/check.json' || u.pathname.indexOf('/works/search.json') !== -1 || u.pathname.indexOf('/signup/') !== -1))) {
      if (exact) return jsonResponse(exact);
      if (u.pathname.indexOf('/works/search.json') !== -1) {
        var kw = '';
        try { kw = u.searchParams.get('keyword') || ''; } catch (e) {}
        if (CFG.searchByKeyword && Object.prototype.hasOwnProperty.call(CFG.searchByKeyword, kw)) return jsonResponse(CFG.searchByKeyword[kw]);
        return jsonResponse(CFG.emptySearch || { success: true, data: { items: [], total: 0 } });
      }
      if (u.pathname.indexOf('/login/check.json') !== -1) return jsonResponse(CFG.loggedOut || { success: false, errorCode: '006', data: null });
      if (u.pathname.indexOf('/signup/current.json') !== -1) return jsonResponse(CFG.loggedOut || { success: false, errorCode: '006', data: null });
      return jsonResponse({ success: false, errorCode: 'OFFLINE_PREVIEW', errorMsg: '离线还原预览未连接线上服务', data: null });
    }
    if (host === 'render.alipay.com') {
      if (exact) return jsonResponse(exact);
      if (u.pathname.indexOf('/_config/index.json') !== -1) return jsonResponse({ monitors: [], v: 1 });
      return jsonResponse({});
    }
    if (host === 'auth.alipay.com' || host === 'auth.stable.alipay.net') {
      if (exact) return jsonResponse(exact);
      return jsonResponse({ success: false, errorMessage: 'OFFLINE_PREVIEW', result: null });
    }
    if (host === 'webgw.stable.alipay.net' || host === 'aipayweb-54.rz00b.dev.alipay.net') {
      return jsonResponse({ success: false, errorCode: '006', errorMsg: '离线预览未登录', data: null });
    }
    return undefined;
  }

  if (nativeFetch) {
    window.fetch = function (input, init) {
      var raw = '';
      try { raw = typeof input === 'string' ? input : (input instanceof URL ? input.href : input.url); } catch (e) { raw = ''; }
      var u;
      try { u = new URL(raw, location.href); } catch (e) { return nativeFetch(input, init); }
      var remote = isRemote(u);
      if (remote) {
        var result = offlineApiResponse(u);
        if (result !== undefined) return Promise.resolve(result);
        CFG.stats.telemetryIntercepts += 1;
        return Promise.resolve(new Response(null, { status: 204, statusText: 'No Content' }));
      }
      // Some original helpers call same-origin API paths in local mode.
      if (u.pathname === '/login/check.json' || u.pathname.indexOf('/works/search.json') !== -1 || u.pathname.indexOf('/signup/') !== -1) {
        var localResult = offlineApiResponse(u);
        if (localResult !== undefined) return Promise.resolve(localResult);
      }
      return nativeFetch(input, init);
    };
  }

  // XMLHttpRequest is used by the original shared telemetry SDK. Keep real XHR
  // for everything else, and answer only telemetry / known API requests locally.
  if (window.XMLHttpRequest) {
    var xhrProto = XMLHttpRequest.prototype;
    var nativeOpen = xhrProto.open;
    var nativeSend = xhrProto.send;
    xhrProto.open = function (method, url) {
      try { this.__payathonOfflineURL = new URL(String(url), location.href).href; } catch (e) { this.__payathonOfflineURL = ''; }
      return nativeOpen.apply(this, arguments);
    };
    xhrProto.send = function () {
      var xhr = this;
      var u;
      try { u = new URL(xhr.__payathonOfflineURL || '', location.href); } catch (e) { return nativeSend.apply(this, arguments); }
      var interceptTelemetry = isRemote(u) && isTelemetryHost(u);
      var interceptApi = isRemote(u) && (API_HOSTS.indexOf(hostOf(u)) !== -1 || hostOf(u) === 'auth.alipay.com' || hostOf(u) === 'render.alipay.com');
      if (!interceptTelemetry && !interceptApi) return nativeSend.apply(this, arguments);
      CFG.stats.telemetryIntercepts += 1;
      var payload = interceptApi ? JSON.stringify(CFG.loggedOut || { success: false, data: null }) : '';
      setTimeout(function () {
        try {
          Object.defineProperty(xhr, 'readyState', { value: 4, configurable: true });
          Object.defineProperty(xhr, 'status', { value: interceptApi ? 200 : 204, configurable: true });
          Object.defineProperty(xhr, 'statusText', { value: interceptApi ? 'OK' : 'No Content', configurable: true });
          Object.defineProperty(xhr, 'responseText', { value: payload, configurable: true });
          Object.defineProperty(xhr, 'response', { value: payload, configurable: true });
          if (typeof xhr.onreadystatechange === 'function') xhr.onreadystatechange();
          if (typeof xhr.onload === 'function') xhr.onload();
          if (typeof xhr.onloadend === 'function') xhr.onloadend();
        } catch (e) {}
      }, 0);
    };
  }

  if (navigator.sendBeacon) {
    var nativeBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function (url, data) {
      try { var u = new URL(url, location.href); if (isRemote(u)) { CFG.stats.telemetryIntercepts += 1; return true; } } catch (e) {}
      return nativeBeacon(url, data);
    };
  }

  // The shared Alipay telemetry SDK creates a hidden tracert iframe. Keep it
  // away from both the network and the CSP console while leaving every
  // first-party visual iframe untouched.
  ['appendChild', 'insertBefore'].forEach(function (method) {
    var native = Node.prototype[method];
    if (typeof native !== 'function') return;
    Node.prototype[method] = function (node) {
      try {
        if (node && node.nodeType === 1 && node.tagName === 'IFRAME') {
          var src = node.getAttribute('src') || '';
          if (src) {
            var u = new URL(src, location.href);
            if (isRemote(u) && isTelemetryHost(u)) {
              CFG.stats.telemetryIntercepts += 1;
              return node;
            }
          }
        }
      } catch (e) {}
      return native.apply(this, arguments);
    };
  });

  // Offline feedback for actions that inherently need the un-mirrored live login
  // backend. Visual dialogs and every in-page control remain original.
  var toastTimer = 0;
  function showOfflineToast(message) {
    var el = document.getElementById('__payathon_offline_toast');
    if (!el) {
      if (!document.body) return;
      el = document.createElement('div');
      el.id = '__payathon_offline_toast';
      el.setAttribute('role', 'status');
      el.setAttribute('aria-live', 'polite');
      el.style.cssText = 'position:fixed;left:50%;bottom:28px;transform:translateX(-50%);z-index:2147483647;max-width:min(92vw,560px);padding:11px 18px;border:1px solid rgba(255,176,111,.55);border-radius:10px;background:rgba(18,18,20,.94);color:#fff7ec;font:13px/1.6 -apple-system,BlinkMacSystemFont,"Segoe UI","PingFang SC","Microsoft YaHei",sans-serif;letter-spacing:.02em;text-align:center;box-shadow:0 10px 40px rgba(0,0,0,.45);backdrop-filter:blur(10px);pointer-events:none;transition:opacity .2s ease;';
      document.body.appendChild(el);
    }
    el.textContent = message;
    el.style.opacity = '1';
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.style.opacity = '0'; }, 3600);
  }
  CFG.showToast = showOfflineToast;

  document.addEventListener('click', function (e) {
    var t = e.target;
    var accountAction = t && t.closest ? t.closest('[data-registration-open],[data-nav-login],[data-account-login-entry],[data-benefit-access]') : null;
    if (accountAction) {
      e.preventDefault();
      e.stopImmediatePropagation();
      CFG.stats.blockedAccountActions += 1;
      showOfflineToast('离线还原模式：登录、报名与权益领取依赖线上账号服务；活动页的视觉、动效与浏览交互均可本地体验。');
      return;
    }
    var a = t && t.closest ? t.closest('a[href]') : null;
    if (!a) return;
    var u;
    try { u = new URL(a.getAttribute('href'), location.href); } catch (err) { return; }
    if (u.origin === location.origin) {
      var localPath = u.pathname.replace(/\/+$/, '') || '/';
      var eventPath = location.pathname.replace(/\/+$/, '') || '/';
      // The capture is scoped to this event page. Other site routes (product
      // pages, community profiles, docs) are not part of the mirror: keep
      // the tab on the reconstructed page and explain instead of showing 404.
      if (localPath !== eventPath && localPath !== '/' && localPath !== '/index.html') {
        e.preventDefault();
        e.stopImmediatePropagation();
        CFG.stats.blockedInternalNavigations += 1;
        showOfflineToast('离线还原范围仅包含本活动页；其他站内页面未收录，需要在线访问。');
      }
      return;
    }
    var host = hostOf(u);
    var pathLower = u.pathname.toLowerCase();
    var needsBackend = host === 'auth.alipay.com' || host.indexOf('auth.') === 0 || pathLower.indexOf('/login') !== -1 || (host === 'render.alipay.com' && u.pathname.indexOf('/p/yuyan/') === 0);
    if (needsBackend) {
      e.preventDefault();
      e.stopImmediatePropagation();
      CFG.stats.blockedExternalNavigations += 1;
      showOfflineToast('离线还原模式：登录 / 报名流程需要线上后端，此入口仅保留原站外观与动效。');
    }
  }, true);

  var nativeWindowOpen = window.open;
  window.open = function (url) {
    try {
      var u = new URL(String(url || ''), location.href);
      if (isRemote(u) && (hostOf(u) === 'auth.alipay.com' || hostOf(u).indexOf('auth.') === 0 || u.pathname.toLowerCase().indexOf('/login') !== -1)) {
        CFG.stats.blockedExternalNavigations += 1;
        showOfflineToast('离线还原模式：登录 / 报名流程需要线上后端，此入口仅保留原站外观与动效。');
        return null;
      }
    } catch (e) {}
    return nativeWindowOpen.apply(window, arguments);
  };
})();
