// Licence numbers, base32, and the small lists an app keeps beside its code.

/** Public keys by number, 32 bytes each. */
export type PublicKeys = ReadonlyMap<number, Uint8Array>;

/** A licence number as people see it, such as `0A3F-92C1-77E0`. */
export function nameOf(number: number): string {
  const hex = number.toString(16).toUpperCase().padStart(12, "0");
  return `${hex.slice(0, 4)}-${hex.slice(4, 8)}-${hex.slice(8)}`;
}

/** Reads a licence number written by `nameOf`. */
export function numberOf(name: string): number | null {
  const hex = name.replaceAll("-", "");
  return /^[0-9A-Fa-f]{12}$/.test(hex) ? parseInt(hex, 16) : null;
}

/** A number as the other libraries read it, which may start with a plus. */
export function readNumber(text: string, most: number): number | null {
  if (!/^\+?[0-9]+$/.test(text)) return null;
  const number = Number(text);
  return number <= most ? number : null;
}

/** Lines end with a line feed, with or without a carriage return before it. */
export function lines(text: string): string[] {
  const all = text.split("\n");
  for (let n = 0; n < all.length - 1; n++) all[n] = all[n].replace(/\r$/, "");
  if (all[all.length - 1] === "") all.pop();
  return all;
}

/** The lines that say something: not empty, not a comment. */
function entries(text: string): string[] {
  return lines(text)
    .map((line) => line.trim())
    .filter((line) => line !== "" && !line.startsWith("#"));
}

/**
 * Reads a list of public keys, one per line: number, public key in hex.
 * `null` if any line is not right.
 */
export function readKeys(text: string): Map<number, Uint8Array> | null {
  const keys = new Map<number, Uint8Array>();
  for (const line of entries(text)) {
    const space = line.indexOf(" ");
    const number = readNumber(line.slice(0, space), 255);
    const hex = line.slice(space + 1).trim();
    if (space < 0 || number === null || !/^[0-9A-Fa-f]{64}$/.test(hex)) return null;
    // The first of two with one number counts.
    if (!keys.has(number)) keys.set(number, Buffer.from(hex, "hex"));
  }
  return keys;
}

/** Reads a list of revoked licences, one licence number per line. `null` if any line is not right. */
export function readRefused(text: string): number[] | null {
  const numbers = entries(text).map(numberOf);
  return numbers.every((number) => number !== null) ? (numbers as number[]) : null;
}

const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/**
 * The bytes, and whether the text is the one way to write them: no spare letter, unused bits zero.
 * A key that was cut off is often not, and must still be told apart by its length.
 */
export function fromBase32(text: string): { bytes: Buffer; exact: boolean } | null {
  const bytes: number[] = [];
  let held = 0;
  let bits = 0;
  for (const letter of text) {
    const value = LETTERS.indexOf(letter);
    if (value < 0) return null;
    held = (held << 5) | value;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push(held >> bits);
    }
    held &= (1 << bits) - 1;
  }
  return { bytes: Buffer.from(bytes), exact: bits < 5 && held === 0 };
}
