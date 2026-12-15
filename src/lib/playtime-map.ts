import type { PlaytimeDay } from './types';

/** One game's time on one local day, as the engine's `playtime_days` returns it. */
export interface PlaytimeDayWire { date: string; gameId: string; seconds: number }

const pad = (n: number): string => String(n).padStart(2, '0');
const ymd = (d: Date): string => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;

/** The past `days` local days ending today; days turn at local midnight. */
export function playtimeWindow(now: Date, days = 365) {
  const start = new Date(now.getFullYear(), now.getMonth(), now.getDate() - (days - 1));
  const end = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  const dates = Array.from({ length: days }, (_, i) =>
    ymd(new Date(start.getFullYear(), start.getMonth(), start.getDate() + i)),
  );
  return {
    from: start.toISOString(),
    to: end.toISOString(),
    utcOffsetMinutes: -now.getTimezoneOffset(),
    dates,
  };
}

/** Sums games per date; one entry per date in `dates`, zero where nothing was played. */
export function playtimeByDay(wire: PlaytimeDayWire[], dates: string[]): PlaytimeDay[] {
  const seconds = new Map<string, number>(dates.map((date) => [date, 0]));
  for (const row of wire) {
    const have = seconds.get(row.date);
    if (have !== undefined) seconds.set(row.date, have + row.seconds);
  }
  return dates.map((date) => ({ date, minutes: Math.round((seconds.get(date) ?? 0) / 60) }));
}
