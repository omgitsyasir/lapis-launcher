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

export const dateToLastPlayed = (date: string): string => `${date}T00:00:00.000Z`;
export const lastPlayedToDate = (iso: string): string => iso.slice(0, 10);

/** The list with `text` added: trimmed, and not twice in any letter case. */
export function addChip(list: string[], text: string): string[] {
  const item = text.trim();
  if (!item || list.some((known) => known.toLowerCase() === item.toLowerCase())) return list;
  return [...list, item];
}
