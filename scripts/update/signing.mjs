import { createPrivateKey, sign, createPublicKey } from "node:crypto";

/** 与桌面端 canonical() 一致：对象键按 Unicode 码点排序，紧凑 JSON，无额外空白。 */
export function canonical(value) {
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value && typeof value === "object") {
    return `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canonical(value[key])}`).join(",")}}`;
  }
  return JSON.stringify(value);
}

export function privateKeyFromBase64(encoded) {
  const key = createPrivateKey({ key: Buffer.from(encoded.trim(), "base64"), format: "der", type: "pkcs8" });
  if (key.asymmetricKeyType !== "ed25519") throw new Error("更新签名密钥必须是 Ed25519");
  return key;
}

export function rawPublicKey(key) {
  return createPublicKey(key).export({ format: "der", type: "spki" }).subarray(-32).toString("base64");
}

export function signPayload(payload, key) {
  return sign(null, Buffer.from(canonical(payload), "utf8"), key).toString("base64");
}

export function signedManifest(payload, key) {
  return { payload, signature: signPayload(payload, key) };
}
