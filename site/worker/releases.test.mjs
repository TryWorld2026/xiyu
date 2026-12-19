import test from "node:test";
import assert from "node:assert/strict";
import { compareVersions, selectRelease, latestRelease } from "./releases.js";

const asset = (name = "update.json") => ({ name, state: "uploaded", url: `https://api.github.test/assets/${name}` });
const release = (tagName, extra = {}) => ({ tag_name: tagName, draft: false, prerelease: tagName.includes("-"), assets: [asset(), asset("Xiyu.zip")], ...extra });

test("semver orders numeric preview identifiers and stable releases", () => {
  assert.ok(compareVersions({ numbers: [1, 0, 0], pre: ["preview", "10"] }, { numbers: [1, 0, 0], pre: ["preview", "2"] }) > 0);
  assert.ok(compareVersions({ numbers: [1, 0, 0], pre: ["preview", "2"] }, { numbers: [1, 0, 0], pre: ["preview", "10"] }) < 0);
  assert.ok(compareVersions({ numbers: [1, 0, 0], pre: [] }, { numbers: [1, 0, 0], pre: ["preview", "99"] }) > 0);
  assert.equal(compareVersions({ numbers: [1, 0, 1], pre: ["preview", "1"] }, { numbers: [1, 0, 0], pre: [] }), 1);
});

test("directory advertises the newest preview and graduates to stable", () => {
  const preview = release("v1.0.0-preview.10");
  const stable = release("v1.0.0");
  const nextPreview = release("v1.0.1-preview.1");
  const input = [release("v1.0.0-preview.3"), preview, stable, nextPreview];
  assert.equal(selectRelease(input, "stable").tag_name, "v1.0.0");
  assert.equal(selectRelease(input, "preview").tag_name, "v1.0.1-preview.1");
  assert.equal(selectRelease([release("v1.0.0-preview.3"), stable], "preview").tag_name, "v1.0.0");
});

test("directory ignores drafts, incomplete releases, and non-semver tags", () => {
  const input = [
    release("v9.0.0", { draft: true }),
    { tag_name: "v8.0.0", draft: false, assets: [asset("only-an-installer.exe")] },
    release("nightly-2026"),
    release("v1.0.0-preview.4"),
  ];
  assert.equal(selectRelease(input, "preview").tag_name, "v1.0.0-preview.4");
  assert.equal(selectRelease(input, "stable"), null);
});

test("API proxies only the selected signed manifest and sets cache policy", async () => {
  const originalFetch = globalThis.fetch;
  const calls = [];
  globalThis.fetch = async (url, options) => {
    calls.push({ url: String(url), options });
    if (String(url).includes("/releases")) {
      return Response.json([
        { ...release("v1.0.0-preview.3"), assets: [{ ...asset(), url: "https://raw.github.test/old/update.json" }] },
        { ...release("v1.0.0-preview.4"), assets: [{ ...asset(), url: "https://raw.github.test/new/update.json" }] },
      ]);
    }
    assert.equal(url, "https://raw.github.test/new/update.json");
    return new Response('{"payload":{"version":"1.0.0-preview.4"},"signature":"c2ln"}');
  };
  try {
    const response = await latestRelease(new Request("https://xiyu.test/api/releases/latest?channel=preview"), {
      RELEASES_API: "https://api.github.test/repos/org/repo/releases",
    });
    assert.equal(response.status, 200);
    assert.equal(response.headers.get("cache-control"), "public, max-age=300, s-maxage=300");
    assert.equal(response.headers.get("x-content-type-options"), "nosniff");
    assert.equal((await response.json()).payload.version, "1.0.0-preview.4");
    assert.equal(calls.length, 2);
    assert.equal(calls[0].options.headers["User-Agent"], "Xiyu-Release-Directory/1.0");
  } finally {
    globalThis.fetch = originalFetch;
  }
});

test("API rejects unsupported methods and channels without contacting GitHub", async () => {
  const post = await latestRelease(new Request("https://xiyu.test/api/releases/latest", { method: "POST" }));
  assert.equal(post.status, 405);
  assert.equal(post.headers.get("allow"), "GET, HEAD");
  const channel = await latestRelease(new Request("https://xiyu.test/api/releases/latest?channel=beta"));
  assert.equal(channel.status, 400);
});
