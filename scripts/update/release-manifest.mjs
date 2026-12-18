import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { createHash } from "node:crypto";
import { signedManifest, privateKeyFromBase64, rawPublicKey } from "./signing.mjs";

const args = {};
for (let i = 2; i < process.argv.length; i += 2) {
  const key = process.argv[i];
  if (!key?.startsWith("--") || !process.argv[i + 1]) throw new Error(`参数无效: ${key}`);
  args[key.slice(2)] = process.argv[i + 1];
}
for (const required of ["version", "channel", "tag", "notes", "installer", "portable", "binary", "out"]) {
  if (!args[required]) throw new Error(`缺少 --${required}`);
}
const repo = process.env.GITHUB_REPOSITORY || args.repo || "TryWorld2026/xiyu";
if (!/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repo)) throw new Error("仓库坐标无效");
const version = args.version.replace(/^v/, "");
const prerelease = version.includes("-");
if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) throw new Error("版本号格式无效");
if ((args.channel === "preview") !== prerelease) throw new Error("channel 与版本预发布标识不一致");
if (args.tag !== `v${version}`) throw new Error("tag 必须与 v+版本 完全一致");
const encoded = process.env.XIYU_UPDATE_SIGNING_KEY;
if (!encoded) throw new Error("缺少 XIYU_UPDATE_SIGNING_KEY");
const key = privateKeyFromBase64(encoded);
const hash = (file) => createHash("sha256").update(readFileSync(file)).digest("hex");
const artifact = (file, withBinary = false) => {
  const bytes = readFileSync(file);
  const name = basename(file);
  if (name !== basename(args[file === args.installer ? "installer" : "portable"])) throw new Error("包名异常");
  return {
    name, size: bytes.length, sha256: hash(file),
    url: `https://github.com/${repo}/releases/download/${args.tag}/${encodeURIComponent(name)}`,
    ...(withBinary ? { binary_sha256: hash(args.binary) } : {}),
  };
};
if (basename(args.installer) !== `Xiyu-Setup-v${version}-x64.exe`) throw new Error("安装器文件名与版本不符");
if (basename(args.portable) !== `Xiyu-v${version}-windows-x64.zip`) throw new Error("免安装包文件名与版本不符");
const payload = {
  schema: 1, version, channel: args.channel,
  published_at: args["published-at"] || new Date().toISOString(),
  notes: readFileSync(args.notes, "utf8").replace(/\r\n/g, "\n").trim().slice(0, 30000),
  page: `https://github.com/${repo}/releases/tag/${args.tag}`,
  installer: artifact(args.installer), portable: artifact(args.portable, true),
};
const manifest = signedManifest(payload, key);
mkdirSync(dirname(resolve(args.out)), { recursive: true });
writeFileSync(args.out, `${JSON.stringify(manifest, null, 2)}\n`, "utf8");
console.log(`已生成签名清单 ${args.out}，公钥 ${rawPublicKey(key)}`);
