import { createPublicKey, verify as verifySignature } from "node:crypto";

// What stands before the 32 bytes of an Ed25519 public key in its DER form.
const DER = Buffer.from("302a300506032b6570032100", "hex");

// The eight points of small order, as they are written.
const SMALL_ORDER = new Set([
  "0100000000000000000000000000000000000000000000000000000000000000",
  "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
  "0000000000000000000000000000000000000000000000000000000000000000",
  "0000000000000000000000000000000000000000000000000000000000000080",
  "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
  "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
  "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
  "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
]);

/**
 * Strict verification over the purpose, the product's id and the body. Node's own would also take
 * a key or the first half of a signature of small order.
 */
export function verify(
  key: Uint8Array,
  purpose: string,
  id: string,
  body: Uint8Array,
  signature: Buffer,
): boolean {
  if (key.length !== 32 || signature.length !== 64) return false;
  if (SMALL_ORDER.has(Buffer.from(key).toString("hex"))) return false;
  if (SMALL_ORDER.has(signature.subarray(0, 32).toString("hex"))) return false;
  const message = Buffer.concat([Buffer.from(`${purpose}\0${id}\0`), body]);
  try {
    const read = createPublicKey({ key: Buffer.concat([DER, key]), format: "der", type: "spki" });
    return verifySignature(null, message, read, signature);
  } catch {
    return false;
  }
}
