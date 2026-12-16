/** Grid entrance: the first cards rise in one after another, the rest simply appear. */

/** Cards past this many stay still, so a long library never feels slow. */
export const STAGGER_CAP = 12;

/** Upper bound for the whole entrance (cap steps plus the rise), in milliseconds. */
export const ENTRANCE_WINDOW_MS = 1200;

/** The delay step for the card at `index`, or null when it should not animate. */
export function staggerStep(index: number): number | null {
  return Number.isInteger(index) && index >= 0 && index < STAGGER_CAP ? index : null;
}

/** What identifies a library "page": a change here replays the entrance, nothing else does. */
export function entranceKey(parts: { section: string; filter: string; sort: string }): string {
  return `${parts.section}|${parts.filter}|${parts.sort}`;
}
