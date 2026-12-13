// The tag catalogue, as expected_discover_tags.json lists it (ids, names, counts, kinds).

import type { Candidate, DiscoveredTag, TagCatalog } from '../search-types';
import { hash, tagArt } from './discover-art';
import { ALL_KNOWN, PLATFORMERS } from './discover-fixtures';

type Row = [id: string, name: string, gameCount: number | null];

const MOODS: Row[] = [
  ['4166', 'Atmospheric', null], ['1684', 'Fantasy', null], ['1654', 'Relaxing', null],
  ['4136', 'Funny', null], ['1667', 'Horror', null], ['3942', 'Sci-fi', null],
  ['5350', 'Family Friendly', null], ['4004', 'Retro', 15562], ['4342', 'Dark', null],
  ['5716', 'Mystery', 13919], ['1719', 'Comedy', null], ['1721', 'Psychological Horror', null],
  ['97376', 'Cozy', 7281], ['552282', 'Wholesome', 2663],
];

const GENRES: Row[] = [
  ['19', 'Action', null], ['21', 'Adventure', null], ['122', 'RPG', null], ['9', 'Strategy', null],
  ['599', 'Simulation', null], ['597', 'Casual', null], ['1664', 'Puzzle', 36404],
  ['1625', 'Platformer', 17864], ['699', 'Racing', null], ['701', 'Sports', null],
  ['1774', 'Shooter', null], ['1662', 'Survival', null], ['1716', 'Roguelike', 16397],
  ['492', 'Indie', null],
];

// Mock only: tags the fixture lacks a count for get a stable made-up one, so every card shows a count.
const countFor = (id: string, given: number | null): number => given ?? 1200 + (hash(`${id}/count`) % 14000);

const tags = (rows: Row[]): DiscoveredTag[] =>
  rows.map(([id, name, gameCount]) => ({ id, name, gameCount: countFor(id, gameCount), artUrls: tagArt(id) }));

export const TAG_CATALOG: TagCatalog = {
  provider: 'lapis-meta-steam',
  groups: [
    { id: 'themes-moods', title: 'Themes & Moods', kind: 'mood', tags: tags(MOODS) },
    { id: 'genres', title: 'Genres', kind: 'genre', tags: tags(GENRES) },
  ],
};

const NAMES = new Map([...MOODS, ...GENRES].map(([id, name]) => [id, name]));

/** Platformer is the recorded fixture; other tags get a stable 8-game slice. */
export function byTag(tagId: string): Omit<Candidate, 'inLibrary'>[] | null {
  if (tagId === '1625') return PLATFORMERS;
  const name = NAMES.get(tagId);
  if (!name) return null;
  const withTag = ALL_KNOWN.filter((item) => item.tags.includes(name));
  const rest = ALL_KNOWN.filter((item) => !item.tags.includes(name));
  const seeded = (list: typeof ALL_KNOWN) =>
    [...list].sort((a, b) => hash(`${tagId}/${a.canonicalId}`) - hash(`${tagId}/${b.canonicalId}`));
  return [...seeded(withTag), ...seeded(rest)].slice(0, 8);
}
