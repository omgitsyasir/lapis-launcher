import type { PlaytimeDay } from '../types';

const END = Date.UTC(2026, 11, 12);
const DAYS = 365;
const DAY_MS = 86_400_000;

/** The devices the sync mock has, in order. Each played the days it owns (see `ownsDay`). */
const DEVICES = ['dev-desktop', 'dev-deck'];

/** A day belongs to one device: the first plays three days in five, the second the rest. A
 *  device the mock does not know has none. */
export function ownsDay(deviceId: string, index: number): boolean {
  const owner = index % 5 < 3 ? 0 : 1;
  return DEVICES.indexOf(deviceId) === owner;
}

/** A year of repeatable playtime: a fixed-seed generator, weighted to weekends. With a device,
 *  only the days that device played; its days and the other's add up to the whole. */
export function mockPlaytime(deviceId?: string): { days: PlaytimeDay[] } {
  let state = 20261212;
  const next = () => {
    state = (state * 48271) % 2147483647;
    return state / 2147483647;
  };
  const days: PlaytimeDay[] = [];
  for (let offset = DAYS - 1; offset >= 0; offset -= 1) {
    const date = new Date(END - offset * DAY_MS);
    const weekend = date.getUTCDay() === 0 || date.getUTCDay() === 6;
    const roll = next();
    const length = next();
    const minutes = roll < (weekend ? 0.2 : 0.45) ? 0 : Math.round(length * (weekend ? 140 : 70));
    const own = deviceId === undefined || ownsDay(deviceId, DAYS - 1 - offset);
    days.push({ date: date.toISOString().slice(0, 10), minutes: own ? minutes : 0 });
  }
  return { days };
}
