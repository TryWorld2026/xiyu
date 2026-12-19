/*
 * Public release directory for Xiyu.
 *
 * GitHub Releases holds the artifacts and their Ed25519-signed manifest.
 * This Worker only chooses which published release to advertise. It cannot
 * approve an update: the desktop app and the download page verify the
 * signature against the public key embedded in their own source.
 */

const REPOSITORY = "TryWorld2026/xiyu";
const RELEASES_API = `https://api.github.com/repos/${REPOSITORY}/releases?per_page=100`;
const MANIFEST_ASSET = "update.json";
const CACHE_SECONDS = 300;

function parseVersion(tag) {
  const match = /^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/.exec(tag || "");
  if (!match) return null;
  const numbers = match.slice(1, 4).map(Number);
  if (numbers.some((n) => !Number.isSafeInteger(n))) return null;
  const pre = match[4] ? match[4].split(".") : [];
  if (pre.some((part) => !part || (part.length > 1 && /^0\d+$/.test(part)))) return null;
  return { numbers, pre, stable: pre.length === 0 };
}

/** Standard SemVer precedence: numeric identifiers compare numerically. */
export function compareVersions(left, right) {
  for (let i = 0; i < 3; i += 1) {
    if (left.numbers[i] !== right.numbers[i]) return left.numbers[i] - right.numbers[i];
  }
  if (!left.pre.length || !right.pre.length) return right.pre.length - left.pre.length;
  for (let i = 0; i < Math.max(left.pre.length, right.pre.length); i += 1) {
    if (left.pre[i] === undefined) return -1;
    if (right.pre[i] === undefined) return 1;
    const a = left.pre[i];
    const b = right.pre[i];
    const aNumber = /^\d+$/.test(a);
    const bNumber = /^\d+$/.test(b);
    if (aNumber && bNumber) {
      const delta = Number(a) - Number(b);
      if (delta) return delta;
    } else if (aNumber !== bNumber) {
      return aNumber ? -1 : 1;
    } else if (a !== b) {
      return a < b ? -1 : 1;
    }
  }
  return 0;
}

/**
 * The preview channel graduates into stable. A visitor asking for preview
 * sees the newest published build on either track; a stable visitor only
 * sees releases without a prerelease suffix.
 */
export function selectRelease(releases, channel) {
  return releases
    .filter((release) => release && !release.draft && (release.tag_name || release.tagName))
    .filter((release) => Array.isArray(release.assets) && release.assets.some(
      (asset) => asset.name === MANIFEST_ASSET && asset.state !== "starter" && asset.state !== "deleted",
    ))
    .map((release) => ({ release, version: parseVersion(release.tag_name || release.tagName) }))
    .filter(({ version }) => version && (channel === "preview" || version.stable))
    .sort((a, b) => compareVersions(b.version, a.version))[0]?.release ?? null;
}

function json(body, status = 200, headers = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "X-Content-Type-Options": "nosniff",
      "Cache-Control": "no-store",
      ...headers,
    },
  });
}

export async function latestRelease(request, environment = {}) {
  if (!["GET", "HEAD"].includes(request.method)) {
    return json({ error: "method_not_allowed" }, 405, { Allow: "GET, HEAD" });
  }
  const url = new URL(request.url);
  const channel = url.searchParams.get("channel") || "preview";
  if (!["preview", "stable"].includes(channel)) {
    return json({ error: "invalid_channel", allowed: ["preview", "stable"] }, 400);
  }

  const cache = typeof caches !== "undefined" && caches.default ? caches.default : null;
  const cacheKey = new Request(`${url.origin}/api/releases/latest?channel=${channel}`, { method: "GET" });
  if (cache) {
    const hit = await cache.match(cacheKey);
    if (hit) return request.method === "HEAD" ? new Response(null, hit) : hit;
  }

  const headers = {
    Accept: "application/vnd.github+json",
    "User-Agent": "Xiyu-Release-Directory/1.0",
    "X-GitHub-Api-Version": "2022-11-28",
  };
  if (environment.GITHUB_TOKEN) headers.Authorization = `Bearer ${environment.GITHUB_TOKEN}`;
  let upstream;
  try {
    upstream = await fetch(environment.RELEASES_API || RELEASES_API, {
      headers,
      cf: { cacheEverything: true, cacheTtl: CACHE_SECONDS },
    });
  } catch {
    return json({ error: "release_directory_unavailable" }, 502);
  }
  if (!upstream.ok) return json({ error: "release_directory_unavailable" }, 502);
  let releases;
  try {
    releases = await upstream.json();
  } catch {
    return json({ error: "release_directory_invalid" }, 502);
  }
  const selected = selectRelease(Array.isArray(releases) ? releases : [], channel);
  if (!selected) return json({ error: "no_release_for_channel", channel }, 404);
  const asset = selected.assets.find((candidate) => candidate.name === MANIFEST_ASSET);
  // Prefer the public download origin. The API asset endpoint consumes the
  // caller's GitHub quota and requires an octet-stream negotiation.
  const assetUrl = asset.browser_download_url || asset.url;
  if (!assetUrl || !String(assetUrl).startsWith("https://")) return json({ error: "manifest_unavailable" }, 502);

  let manifest;
  try {
    const response = await fetch(assetUrl, {
      headers: { Accept: "application/octet-stream", "User-Agent": headers["User-Agent"], ...(environment.GITHUB_TOKEN ? { Authorization: `Bearer ${environment.GITHUB_TOKEN}` } : {}) },
      redirect: "follow",
    });
    if (!response.ok) return json({ error: "manifest_unavailable" }, 502);
    manifest = await response.text();
    JSON.parse(manifest);
  } catch {
    return json({ error: "manifest_unavailable" }, 502);
  }

  const result = new Response(manifest, {
    status: 200,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "X-Content-Type-Options": "nosniff",
      "Cache-Control": `public, max-age=${CACHE_SECONDS}, s-maxage=${CACHE_SECONDS}`,
    },
  });
  if (cache) await cache.put(cacheKey, result.clone());
  return request.method === "HEAD" ? new Response(null, result) : result;
}

export default {
  async fetch(request, environment) {
    const url = new URL(request.url);
    if (url.pathname === "/api/releases/latest") return latestRelease(request, environment);
    if (url.pathname.startsWith("/api/")) return json({ error: "not_found" }, 404);
    return environment.ASSETS.fetch(request);
  },
};
