// What an app keeps between starts. See `GUIDE.md`.

import { formatDay, parseDay, type Day } from "./day";
import { nameOf, numberOf } from "./text";

const HEADER = "Vindis kept 1";
const LIST = "list:"; // the line after which the kept list follows, as it was fetched

/**
 * What an app saves between starts, beside the pasted key: written with `toString`, read with
 * `Kept.read`. It holds nothing secret.
 */
export class Kept {
  /** The latest day seen, so that a clock set back does not help. */
  latest: Day | null = null;
  /** Licences found on a list, and the day each first was. */
  listed: { number: number; day: Day }[] = [];
  /** The last list taken; empty for none. */
  list = "";

  /** Reads what `toString` wrote. Anything else gives an empty one, as at the first start. */
  static read(text: string): Kept {
    const kept = new Kept();
    let at = 0;
    const next = (): string => {
      const feed = text.indexOf("\n", at);
      const end = feed < 0 ? text.length : feed + 1;
      const line = text.slice(at, end).trimEnd();
      at = end;
      return line;
    };
    if (next() !== HEADER) return kept;
    while (at < text.length) {
      const line = next();
      if (line === LIST) {
        kept.list = text.slice(at);
        break;
      }
      if (line.startsWith("latest: ")) {
        kept.latest = parseDay(line.slice(8));
      } else if (line.startsWith("listed: ")) {
        const [name, ...rest] = line.slice(8).split(" ");
        const number = numberOf(name);
        const day = parseDay(rest.join(" "));
        if (number !== null && day !== null) kept.listed.push({ number, day });
      }
    }
    return kept;
  }

  toString(): string {
    let out = `${HEADER}\n`;
    if (this.latest !== null) out += `latest: ${formatDay(this.latest)}\n`;
    for (const { number, day } of this.listed) out += `listed: ${nameOf(number)} ${formatDay(day)}\n`;
    if (this.list !== "") out += `${LIST}\n${this.list}`;
    return out;
  }
}
