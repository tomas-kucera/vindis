import type { Day } from "./day";
import { LicenceError } from "./error";
import { nameOf } from "./text";

const HEAD = 18; // bytes of the payload before the owner's name
const ENDS = 1;
const FEATURE = 2;
const OPTIONAL = 128; // fields from this tag on may be skipped by a reader that does not know them

/** The longest name of an owner, in bytes. */
export const LONGEST_OWNER = 120;
/** The longest name of a feature, in bytes. */
export const LONGEST_FEATURE = 40;

/** A feature granted by name. */
export interface Grant {
  feature: string;
  /** The last day it is granted; `null` for as long as the licence. */
  ends: Day | null;
}

/** What a key says. */
export class Licence {
  constructor(
    /** What it means is the product's to say. */
    readonly kind: number,
    /** Names the licence, such as in the list of revoked ones. */
    readonly number: number,
    readonly issued: Day,
    /** Features that came out up to this day are covered; `null` for all. */
    readonly updatesUntil: Day | null,
    /** The last day the licence is valid; `null` for good. */
    readonly ends: Day | null,
    readonly people: number,
    readonly owner: string,
    readonly features: readonly Grant[],
  ) {}

  /** The licence number as people see it. */
  get name(): string {
    return nameOf(this.number);
  }

  validOn(today: Day): boolean {
    return this.ends === null || today <= this.ends;
  }

  /** Whether a feature that came out on `released` is covered by the date of updates. */
  covers(released: Day): boolean {
    return this.updatesUntil === null || released <= this.updatesUntil;
  }

  /** Whether a feature is granted by name on this day. */
  grants(feature: string, today: Day): boolean {
    return this.features.some((g) => g.feature === feature && (g.ends === null || today <= g.ends));
  }

  /** The usual rule: the licence is valid, and the feature is covered or granted. */
  opens(feature: string, released: Day, today: Day): boolean {
    return this.validOn(today) && (this.covers(released) || this.grants(feature, today));
  }
}

function utf8(bytes: Uint8Array): string {
  try {
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
  } catch {
    throw new LicenceError("Wrong");
  }
}

/** What a payload says, once its signature is checked. */
export function parse(payload: Buffer): Licence {
  const wrong = () => new LicenceError("Wrong");
  const day = (bytes: Buffer, at: number): Day | null => bytes.readUInt16BE(at) || null;
  const end = HEAD + payload[HEAD - 1];
  if (end > payload.length) throw wrong();
  const name = payload.subarray(HEAD, end);
  const owner = utf8(name);
  if (name.length < 1 || name.length > LONGEST_OWNER || /\p{Cc}/u.test(owner)) throw wrong();
  const issued = day(payload, 11);
  if (issued === null) throw wrong();

  let ends: Day | null = null;
  const features: Grant[] = [];
  for (let rest = payload.subarray(end); rest.length > 0; ) {
    if (rest.length < 2 || rest.length - 2 < rest[1]) throw wrong();
    const tag = rest[0];
    const value = rest.subarray(2, 2 + rest[1]);
    rest = rest.subarray(2 + rest[1]);
    if (tag === ENDS && value.length === 2 && ends === null) {
      ends = day(value, 0);
      if (ends === null) throw wrong();
    } else if (tag === FEATURE && value.length > 2) {
      const feature = utf8(value.subarray(2));
      const known = features.some((g) => g.feature === feature);
      if (value.length - 2 > LONGEST_FEATURE || !/^[a-z0-9._-]+$/.test(feature) || known) {
        throw wrong();
      }
      features.push({ feature, ends: day(value, 0) });
    } else if (tag === ENDS || tag === FEATURE) {
      throw wrong();
    } else if (tag < OPTIONAL) {
      throw new LicenceError("Newer");
    }
  }
  return new Licence(
    payload[4],
    payload.readUIntBE(5, 6),
    issued,
    day(payload, 13),
    ends,
    payload.readUInt16BE(15),
    owner,
    features,
  );
}

export { HEAD };
