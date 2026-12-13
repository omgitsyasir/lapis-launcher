// Pure search helpers: no DOM, no Svelte, so node --test can load them.

import type { Candidate } from './search-types';

export const RECENT_MAX = 10;
export const TINT_COUNT = 8;
export const INSTALLED_STATES = ['Installed', 'Running', 'Suspended'];

const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

export function pushRecent(list: string[], query: string): string[] {
  const text = query.trim();
  if (!text) return list;
  return [text, ...list.filter((item) => !same(item, text))].slice(0, RECENT_MAX);
}

export const removeRecent = (list: string[], query: string): string[] =>
  list.filter((item) => item !== query);

export function parseRecent(raw: unknown): string[] {
  if (!Array.isArray(raw)) return [];
  return raw
    .filter((item): item is string => typeof item === 'string' && item.trim() !== '')
    .slice(0, RECENT_MAX);
}

const normalise = (text: string) =>
  text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();

function score(title: string, query: string): number {
  if (title.startsWith(query)) return 4;
  if (title.split(' ').some((word) => word.startsWith(query))) return 3;
  if (title.includes(query)) return 2;
  const squeezed = query.replace(/ /g, '');
  let at = 0;
  for (const char of title) if (char === squeezed[at]) at += 1;
  return squeezed && at === squeezed.length ? 1 : 0;
}

/** Fuzzy title match: prefix > word start > substring > in-order letters. */
export function matchLocal<T extends { title: string }>(games: T[], query: string, limit = 8): T[] {
  const needle = normalise(query);
  if (!needle) return [];
  return games
    .map((game) => ({ game, rank: score(normalise(game.title), needle) }))
    .filter(({ rank }) => rank > 0)
    .sort((a, b) => b.rank - a.rank || a.game.title.localeCompare(b.game.title))
    .slice(0, limit)
    .map(({ game }) => game);
}

export function hideInstalled(
  candidates: Candidate[],
  games: { id: string; state: string }[],
  on: boolean,
): Candidate[] {
  if (!on) return candidates;
  const installed = new Set(games.filter((g) => INSTALLED_STATES.includes(g.state)).map((g) => g.id));
  return candidates.filter((item) => !(item.inLibrary && installed.has(item.inLibrary)));
}

/** FNV-1a of the id, folded to 1..TINT_COUNT. */
export function tintFor(tagId: string): number {
  let hash = 0x811c9dc5;
  for (let i = 0; i < tagId.length; i++) {
    hash ^= tagId.charCodeAt(i);
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return (hash % TINT_COUNT) + 1;
}

export function candidateArt(item: Candidate, kind: 'cover' | 'wide'): string | null {
  const { coverUrl, capsuleUrl, headerUrl, heroUrl } = item.artwork;
  const order = kind === 'cover' ? [coverUrl, capsuleUrl, headerUrl] : [heroUrl, headerUrl, capsuleUrl, coverUrl];
  return order.find((url) => !!url) ?? null;
}
