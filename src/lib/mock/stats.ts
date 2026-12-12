import type { PlaytimeDay, PlaytimeStats } from '../types';

const END = Date.UTC(2026, 11, 12);
const DAYS = 365;
const DAY_MS = 86_400_000;

/** A year of repeatable playtime: a fixed-seed generator, weighted to weekends. */
export function mockPlaytime(): PlaytimeStats {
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
    const minutes = roll < (weekend ? 0.2 : 0.45) ? 0 : Math.round(length * (weekend ? 300 : 150));
    days.push({ date: date.toISOString().slice(0, 10), minutes });
  }
  return { days, totalMinutes: days.reduce((sum, day) => sum + day.minutes, 0) };
}
