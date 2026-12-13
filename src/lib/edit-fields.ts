// Small pure helpers behind the Edit Game fields.

import { formatPlaytime } from './format.ts';
import type { GameLink } from './user-types';

/** A new list with the link moved one place; the same order at either end. */
export function moveLink(links: GameLink[], index: number, by: -1 | 1): GameLink[] {
  const to = index + by;
  const next = [...links];
  if (index < 0 || index >= links.length || to < 0 || to >= links.length) return next;
  [next[index], next[to]] = [next[to]!, next[index]!];
  return next;
}

/** '2h 24m', '2h', '45m' or a plain number of minutes, as seconds; `null` for anything else. */
export function parsePlaytime(text: string): number | null {
  const value = text.trim().toLowerCase();
  if (/^\d+$/.test(value)) return Number(value) * 60;
  const match = /^(?:(\d+)\s*h)?\s*(?:(\d+)\s*m)?$/.exec(value);
  if (!match || (match[1] === undefined && match[2] === undefined)) return null;
  return (Number(match[1] ?? 0) * 60 + Number(match[2] ?? 0)) * 60;
}

export const formatPlaytimeInput = (seconds: number): string => formatPlaytime(Math.floor(seconds / 60));

/** A picked day as local midnight, so the day shown later is the day picked. */
export function dateToLastPlayed(date: string): string {
  const [y = 0, m = 1, d = 1] = date.split('-').map(Number);
  const at = new Date(0);
  at.setFullYear(y, m - 1, d); // unlike `new Date(y, ..)`, keeps years 0-99
  at.setHours(0, 0, 0, 0);
  // Out of range: keep the text so the existing validation rejects it.
  if (Number.isNaN(at.getTime())) return `${date}T00:00:00.000Z`;
  return at.toISOString();
}

export function lastPlayedToDate(iso: string): string {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return iso.split('T')[0] ?? iso;
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${String(at.getFullYear()).padStart(4, '0')}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;
}

/** The list with `text` added: trimmed, and not twice in any letter case. */
export function addChip(list: string[], text: string): string[] {
  const item = text.trim();
  if (!item || list.some((known) => known.toLowerCase() === item.toLowerCase())) return list;
  return [...list, item];
}
