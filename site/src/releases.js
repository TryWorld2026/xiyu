/*
 * The page ships with a complete, working download for preview.3. When the
 * signed release directory answers, the same facts are refreshed in place.
 * Only an Ed25519 manifest carrying the release key can change these links.
 */

const REPOSITORY = "TryWorld2026/xiyu";
const PUBLIC_KEY = "64BLV8h32YdHu/HuAqRqqzibAgKGf06lINSUIRB5ZPg=";
const ENDPOINT = "/api/releases/latest?channel=preview";
const BUNDLED_VERSION = "1.0.0-preview.3";

function canonical(value) {
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value && typeof value === "object") {
    return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonical(value[key])}`).join(",")}}`;
  }
  return JSON.stringify(value);
}

function decodeBase64(text) {
  const raw = atob(text);
  return Uint8Array.from(raw, (character) => character.charCodeAt(0));
}

function parseVersion(text) {
  const match = /^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/.exec(text);
  return match ? { core: match.slice(1, 4).map(Number), pre: match[4] ? match[4].split(".") : [] } : null;
}

function newer(candidate, bundled) {
  for (let index = 0; index < 3; index += 1) {
    if (candidate.core[index] !== bundled.core[index]) return candidate.core[index] > bundled.core[index];
  }
  if (!candidate.pre.length || !bundled.pre.length) return bundled.pre.length > 0 && !candidate.pre.length;
  for (let index = 0; index < Math.max(candidate.pre.length, bundled.pre.length); index += 1) {
    if (candidate.pre[index] === undefined) return false;
    if (bundled.pre[index] === undefined) return true;
    const left = candidate.pre[index];
    const right = bundled.pre[index];
    if (left === right) continue;
    const leftNumber = /^\d+$/.test(left);
    const rightNumber = /^\d+$/.test(right);
    if (leftNumber && rightNumber) return Number(left) > Number(right);
    if (leftNumber !== rightNumber) return !leftNumber;
    return left > right;
  }
  return false;
}

function artifactIsTrusted(artifact, expectedName, version, withBinary) {
  const tag = `v${version}`;
  return Boolean(artifact)
    && artifact.name === expectedName
    && Number.isSafeInteger(artifact.size) && artifact.size > 0 && artifact.size <= 200 * 1024 * 1024
    && /^[0-9a-f]{64}$/i.test(artifact.sha256)
    && artifact.url === `https://github.com/${REPOSITORY}/releases/download/${tag}/${expectedName}`
    && (withBinary ? /^[0-9a-f]{64}$/i.test(artifact.binary_sha256 || "") : artifact.binary_sha256 == null);
}

export function isTrustedRelease(payload) {
  if (!payload || payload.schema !== 1) return false;
  const version = parseVersion(payload.version);
  if (!version || !["preview", "stable"].includes(payload.channel)) return false;
  if ((payload.channel === "preview") !== (version.pre.length > 0)) return false;
  return payload.page === `https://github.com/${REPOSITORY}/releases/tag/v${payload.version}`
    && typeof payload.notes === "string" && payload.notes.length <= 32 * 1024
    && artifactIsTrusted(payload.installer, `Xiyu-Setup-v${payload.version}-x64.exe`, payload.version, false)
    && artifactIsTrusted(payload.portable, `Xiyu-v${payload.version}-windows-x64.zip`, payload.version, true);
}

export async function verifyManifest(envelope, subtle = globalThis.crypto?.subtle) {
  if (!envelope || typeof envelope.signature !== "string" || !envelope.payload || !subtle) return false;
  try {
    const key = await subtle.importKey("raw", decodeBase64(PUBLIC_KEY), { name: "Ed25519" }, false, ["verify"]);
    const valid = await subtle.verify(
      { name: "Ed25519" }, key, decodeBase64(envelope.signature),
      new TextEncoder().encode(canonical(envelope.payload)),
    );
    return valid && isTrustedRelease(envelope.payload);
  } catch {
    return false;
  }
}

export function presentRelease(payload) {
  const preview = payload.channel === "preview";
  const setText = (selector, text) => {
    for (const element of document.querySelectorAll(selector)) element.textContent = text;
  };
  setText("[data-release-status]", preview ? "预览版已上线" : "正式版已上线");
  setText("[data-release-version]", `v${payload.version}`);
  setText("[data-release-channel]", preview ? payload.version.replace(/^\d+\.\d+\.\d+-/, "") : `v${payload.version}`);
  setText("[data-release-warning]", preview ? "未签名的预览版本" : "未签名版本");

  const installer = document.querySelector("[data-release-installer]");
  const portable = document.querySelector("[data-release-portable]");
  const notes = document.querySelector("[data-release-notes]");
  if (installer) {
    installer.href = payload.installer.url;
    const size = installer.querySelector("[data-release-installer-size]");
    if (size) size.textContent = `${(payload.installer.size / 1_000_000).toFixed(1)} MB`;
    installer.setAttribute("aria-label", `下载汐屿 v${payload.version} 安装程序，Windows x64，${(payload.installer.size / 1_000_000).toFixed(1)} MB`);
  }
  if (portable) {
    portable.href = payload.portable.url;
    const size = portable.querySelector("[data-release-portable-size]");
    if (size) size.textContent = `${(payload.portable.size / 1_000_000).toFixed(1)} MB`;
    portable.setAttribute("aria-label", `下载汐屿 v${payload.version} 免安装版，Windows x64，${(payload.portable.size / 1_000_000).toFixed(1)} MB`);
  }
  if (notes) notes.href = payload.page;
  document.documentElement.dataset.release = "remote";
  window.dispatchEvent(new CustomEvent("xiyu:release", { detail: payload.version }));
}

export async function initReleases() {
  document.documentElement.dataset.release = "bundled";
  try {
    const response = await fetch(ENDPOINT, {
      headers: { Accept: "application/json" },
      signal: AbortSignal.timeout(8_000),
    });
    if (!response.ok) return;
    const envelope = await response.json();
    const bundled = parseVersion(BUNDLED_VERSION);
    const offered = envelope.payload && parseVersion(envelope.payload.version);
    if (!offered || !newer(offered, bundled) || !(await verifyManifest(envelope))) return;
    presentRelease(envelope.payload);
  } catch {
    // Offline or still on a static host: keep the complete bundled download.
  }
}
