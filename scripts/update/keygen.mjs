import { generateKeyPairSync } from "node:crypto";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { privateKeyFromBase64, rawPublicKey } from "./signing.mjs";

const output = resolve(process.argv[2] || "");
if (!process.argv[2] || existsSync(`${output}.b64`)) {
  console.error("用法: node keygen.mjs <不存在的私钥输出前缀>");
  process.exit(2);
}
mkdirSync(dirname(output), { recursive: true });
const { privateKey } = generateKeyPairSync("ed25519");
const der = privateKey.export({ format: "der", type: "pkcs8" });
const encoded = der.toString("base64");
writeFileSync(`${output}.b64`, `${encoded}\n`, { encoding: "utf8", mode: 0o600 });
writeFileSync(`${output}.pem`, privateKey.export({ format: "pem", type: "pkcs8" }), { encoding: "utf8", mode: 0o600 });
console.log(`PUBLIC_KEY_BASE64=${rawPublicKey(privateKeyFromBase64(encoded))}`);
console.error(`私钥仅写入 ${output}.b64 与 ${output}.pem；请将前者备份到密码管理器，并设为 GitHub secret XIYU_UPDATE_SIGNING_KEY。不要提交。`);
