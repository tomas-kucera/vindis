// Licence keys an app checks offline. Nothing here needs the internet or the time.
// The format is in `FORMAT.md`. For the main process of an Electron app, or any Node program.

import { after, parseDay, type Day } from "./day";
import { LicenceError, ListError } from "./error";
import { Kept } from "./kept";
import { HEAD, parse, type Licence } from "./licence";
import { fromBase32, lines, numberOf, readNumber, type PublicKeys } from "./text";
import { verify } from "./verify";

export { after, formatDay, newDay, nextYear, parseDay, today, type Day } from "./day";
export { LicenceError, ListError, type LicenceErrorCode, type ListErrorCode } from "./error";
export { Kept } from "./kept";
export { Licence, LONGEST_FEATURE, LONGEST_OWNER, type Grant } from "./licence";
export { nameOf, numberOf, readKeys, readRefused, type PublicKeys } from "./text";

const FORMAT = 1;
const SIGNATURE = 64;
/** The first line of a list, without its format number. */
const LIST_HEADER = "Vindis refused ";
/** How long an app warns before a revoked licence stops. */
export const WARNING_DAYS = 14;

/** The signed list of revoked licences, which an app fetches. */
export interface RefusedList {
  /** Rises with every list. An app never takes a lower one than it has. */
  number: number;
  issued: Day;
  refused: number[];
}

/**
 * What has become of a licence that is on the list. `firstSeen` is the day the app first found its
 * licence on a list. Until `stops` the licence still works, and the app says it stops on that day.
 */
export function standing(firstSeen: Day, today: Day): { stops: Day; refused: boolean } {
  const stops = after(firstSeen, WARNING_DAYS);
  return { stops, refused: today >= stops };
}

/** A licence the app accepts. */
export interface Checked {
  licence: Licence;
  /** The day to judge it by, such as with `licence.opens`: never before one seen earlier. */
  today: Day;
  /** The licence is revoked and stops on this day; the app says so. `null` if it is not. */
  stops: Day | null;
}

/** What an app knows of itself. */
export class Product {
  /** Signed with every key, such as `cursoris`. */
  readonly id: string;
  /** What its keys start with, capital letters and digits, such as `CURSORIS`. */
  readonly prefix: string;
  /** The public keys it accepts, by number. */
  readonly keys: PublicKeys;
  /** Licence numbers it no longer accepts. */
  readonly refused: readonly number[];

  constructor(product: {
    id: string;
    prefix: string;
    keys: PublicKeys;
    refused?: readonly number[];
  }) {
    this.id = product.id;
    this.prefix = product.prefix;
    this.keys = product.keys;
    this.refused = product.refused ?? [];
  }

  /**
   * Reads a key as it was pasted: spaces, line breaks and dashes do not matter, nor does case.
   * Throws `LicenceError`.
   */
  read(text: string): Licence {
    const letters = text.replace(/[^A-Za-z0-9]/g, "").toUpperCase();
    if (!letters.startsWith(this.prefix)) throw new LicenceError("NotAKey");
    const read = fromBase32(letters.slice(this.prefix.length));
    if (!read) throw new LicenceError("Wrong");
    const { bytes, exact } = read;
    if (bytes.length === 0) throw new LicenceError("NotWhole");
    if (bytes[0] !== FORMAT) throw new LicenceError(bytes[0] > FORMAT ? "Newer" : "Wrong");
    if (bytes.length < 3) throw new LicenceError("NotWhole");
    const length = bytes.readUInt16BE(1);
    if (bytes.length < length + SIGNATURE) throw new LicenceError("NotWhole");
    if (bytes.length > length + SIGNATURE || !exact || length < HEAD) {
      throw new LicenceError("Wrong");
    }
    const payload = bytes.subarray(0, length);
    // A signing key made after this version came out is not known here.
    const key = this.keys.get(payload[3]);
    if (!key) throw new LicenceError("Newer");
    if (!verify(key, "Vindis licence 1", this.id, payload, bytes.subarray(length))) {
      throw new LicenceError("Wrong");
    }
    const licence = parse(payload);
    if (this.refused.includes(licence.number)) throw new LicenceError("Refused");
    return licence;
  }

  /** Reads a list with the public keys for lists, which are not those for licences. Throws `ListError`. */
  readList(text: string, listKeys: PublicKeys): RefusedList {
    const all = lines(text);
    if (!all[0]?.startsWith(LIST_HEADER)) throw new ListError("NotAList");
    const format = readNumber(all[0].slice(LIST_HEADER.length), 0xffffffff);
    if (!format) throw new ListError("Wrong");
    if (format > 1) throw new ListError("Newer");

    const last = all.pop()!;
    if (!/^signature: [0-9A-Fa-f]{128}$/.test(last) || all.length < 4) throw new ListError("Wrong");
    const signature = Buffer.from(last.slice("signature: ".length), "hex");
    const field = (line: string, name: string, most: number): number => {
      const value = line.startsWith(name) ? readNumber(line.slice(name.length), most) : null;
      if (value === null) throw new ListError("Wrong");
      return value;
    };
    const key = listKeys.get(field(all[1], "key: ", 255));
    if (!key) throw new ListError("Newer");
    // Line ends may have been changed on the way; the signature is over plain ones.
    const body = Buffer.from(all.join("\n") + "\n");
    if (!verify(key, "Vindis refused 1", this.id, body, signature)) throw new ListError("Wrong");

    const number = field(all[2], "list: ", Number.MAX_SAFE_INTEGER);
    const issued = all[3].startsWith("day: ") ? parseDay(all[3].slice(5)) : null;
    if (issued === null) throw new ListError("Wrong");
    const refused = all.slice(4).map((line) => {
      const licence = numberOf(line);
      if (licence === null) throw new ListError("Wrong");
      return licence;
    });
    return { number, issued, refused };
  }

  private keptList(kept: Kept, listKeys: PublicKeys): RefusedList | null {
    try {
      return this.readList(kept.list, listKeys);
    } catch (error) {
      if (error instanceof ListError) return null;
      throw error;
    }
  }

  /**
   * Keeps a fetched list of revoked licences if it is genuine and not older than the one kept.
   * `true` if it was taken. Throws `ListError`. If fetching fails, call nothing: the app carries on.
   */
  takeList(kept: Kept, fetched: string, listKeys: PublicKeys): boolean {
    const list = this.readList(fetched, listKeys);
    const old = this.keptList(kept, listKeys);
    if (old && list.number < old.number) return false;
    kept.list = fetched;
    return true;
  }

  /**
   * What an app asks at each start, and after taking a list: is this key good now? Pass `today()`,
   * and save `kept` afterwards, also after an error. Throws `LicenceError`.
   *
   * A revoked licence is accepted for `WARNING_DAYS` from the day it is first found on a list,
   * with `stops` set, and after that is refused.
   */
  check(kept: Kept, pasted: string, listKeys: PublicKeys, today: Day): Checked {
    const day = Math.max(today, kept.latest ?? today);
    kept.latest = day;
    const licence = this.read(pasted);
    const checked: Checked = { licence, today: day, stops: null };
    const list = this.keptList(kept, listKeys);
    if (!list) return checked;
    // Forgotten only once a list no longer holds it, so that another key pasted in between does
    // not start the warning anew.
    kept.listed = kept.listed.filter((seen) => list.refused.includes(seen.number));
    if (!list.refused.includes(licence.number)) return checked;
    let seen = kept.listed.find((s) => s.number === licence.number);
    if (!seen) {
      seen = { number: licence.number, day };
      kept.listed.push(seen);
    }
    const { stops, refused } = standing(seen.day, day);
    if (refused) throw new LicenceError("Refused");
    checked.stops = stops;
    return checked;
  }
}
