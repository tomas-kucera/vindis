// A day of the calendar.

/** A day, counted from the end of 2019: 1 is 1 January 2020. */
export type Day = number;

const START = Date.UTC(2019, 11, 31);
const MILLISECONDS = 86_400_000;
const LAST = 0xffff;

/** `null` if there is no such day, or it is out of range (2020 to 2198). */
export function newDay(year: number, month: number, day: number): Day | null {
  if (![year, month, day].every(Number.isInteger)) return null;
  if (year < 2020 || year > 2198 || month < 1 || month > 12 || day < 1 || day > 31) return null;
  const at = new Date(Date.UTC(year, month - 1, day));
  // A day the month does not have runs into the next one.
  return at.getUTCDate() === day ? (at.getTime() - START) / MILLISECONDS : null;
}

/** Today, in world time. */
export function today(): Day {
  return Math.min(Math.max(Math.floor((Date.now() - START) / MILLISECONDS), 1), LAST);
}

/** The day this many days later. */
export function after(day: Day, days: number): Day {
  return Math.min(day + days, LAST);
}

/** The same day a year later; 28 February for the 29th. */
export function nextYear(day: Day): Day {
  const at = new Date(START + day * MILLISECONDS);
  const [y, m, d] = [at.getUTCFullYear() + 1, at.getUTCMonth() + 1, at.getUTCDate()];
  return newDay(y, m, d) ?? newDay(y, m, d - 1) ?? day;
}

/** Writes a day as `2027-01-05`. */
export function formatDay(day: Day): string {
  return new Date(START + day * MILLISECONDS).toISOString().slice(0, 10);
}

/** Reads `2027-01-05`; `null` if it is no day. */
export function parseDay(text: string): Day | null {
  const parts = text.trim().split("-");
  if (parts.length !== 3 || !parts.every((part) => /^\+?[0-9]+$/.test(part))) return null;
  const [year, month, day] = parts.map(Number);
  return newDay(year, month, day);
}
