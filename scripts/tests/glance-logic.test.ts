import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  gameLinks, glanceRows, glanceTags, glanceTiles, multiplayerKinds, splitTags,
} from '../../src/lib/glance-logic.ts';
import type { GameDetails } from '../../src/lib/media-types.ts';

const BARE = {
  canonicalId: 'steam:1', shortDescription: null, about: null, developers: [], publishers: [],
  releaseDate: null, genres: [], features: [], controllerSupport: null, deck: null, buildId: null,
  review: null, metacritic: null, screenshots: [], trailers: [], dlc: [], achievements: [],
  progress: 'unknown', launchProfiles: [], saveRules: [],
} as unknown as GameDetails;
const OFF = { kind: 'off' } as const;
const NOW = Date.parse('2026-12-16T12:00:00Z');

test('a game with no data only has the cloud tile', () => {
  const tiles = glanceTiles({ details: null, cloud: OFF, probe: null, now: NOW });
  assert.deepEqual(tiles.map((tile) => tile.key), ['cloud']);
  assert.equal(tiles[0]?.value, 'Off');
});

test('every tile shows when its data exists, in order', () => {
  const details = {
    ...BARE,
    achievements: [{ unlocked: true }, { unlocked: false }, { unlocked: false }, { unlocked: false }],
    progress: 'known',
    controllerSupport: 'full',
    deck: 'verified',
    features: ['Online Co-op', 'Rich Presence'],
  } as unknown as GameDetails;
  const tiles = glanceTiles({ details, cloud: { kind: 'synced', at: '2026-12-16T10:00:00Z' }, probe: null, now: NOW });
  assert.deepEqual(tiles.map((tile) => tile.key), ['achievements', 'cloud', 'controller', 'deck', 'multiplayer', 'presence']);
  assert.equal(tiles[0]?.value, '1 of 4');
  assert.equal(tiles[0]?.progress, 0.25);
  assert.equal(tiles[1]?.value, 'Synced 2 h ago');
  assert.equal(tiles[4]?.value, 'Co-op');
});

test('unknown achievement progress has a count and no bar', () => {
  const details = { ...BARE, achievements: [{ unlocked: false }] } as unknown as GameDetails;
  const [tile] = glanceTiles({ details, cloud: OFF, probe: null });
  assert.equal(tile?.value, '1');
  assert.equal(tile?.progress, undefined);
});

test('multiplayer kinds', () => {
  assert.deepEqual(multiplayerKinds(['Single-player']), []);
  assert.deepEqual(multiplayerKinds(['Multi-player']), ['Multiplayer']);
  assert.deepEqual(multiplayerKinds(['Co-op', 'Online PvP', 'Multi-player']), ['Co-op', 'PvP']);
});

test('rows without a value are hidden', () => {
  assert.deepEqual(glanceRows({ developer: '', details: null }), []);
  const rows = glanceRows({
    developer: 'Kiln & Co',
    details: {
      ...BARE, publishers: ['Kiln & Co', 'Other'], releaseDate: '2025-03-14', buildId: '17',
      review: { score: 8, percent: 91 }, metacritic: 88,
    },
  });
  assert.deepEqual(rows.map((row) => row.label), ['Developer', 'Publisher', 'Released', 'Build', 'Reviews', 'Metacritic']);
  assert.equal(rows[1]?.value, 'Kiln & Co, Other');
  assert.equal(rows[2]?.value, '14 Mar 2025');
  assert.equal(rows[4]?.value, 'Very Positive · 91%');
});

test('a release date that is not ISO is kept as written, and the store fills a missing developer', () => {
  const rows = glanceRows({ developer: '', details: { ...BARE, developers: ['A'], releaseDate: 'Coming soon' } });
  assert.deepEqual(rows, [{ label: 'Developer', value: 'A' }, { label: 'Released', value: 'Coming soon' }]);
});

test('tags: genres then features, unique, split after four', () => {
  const tags = glanceTags('', { ...BARE, genres: ['Action', 'RPG'], features: ['rpg', 'Co-op', 'Achievements', 'Controller'] });
  assert.deepEqual(tags, ['Action', 'RPG', 'Co-op', 'Achievements', 'Controller']);
  assert.deepEqual(splitTags(tags), { shown: tags.slice(0, 4), rest: ['Controller'] });
  assert.deepEqual(splitTags(['a', 'b']), { shown: ['a', 'b'], rest: [] });
  assert.deepEqual(glanceTags('Roguelike, Action', null), ['Roguelike', 'Action']);
});

test('links: Steam games get store and wiki, the website needs http(s)', () => {
  assert.deepEqual(gameLinks('gog:5', null), []);
  assert.deepEqual(gameLinks('steam:620', 'https://example.com').map((link) => link.key), ['store', 'website', 'wiki']);
  assert.deepEqual(gameLinks('steam:620', 'javascript:alert(1)').map((link) => link.key), ['store', 'wiki']);
  assert.deepEqual(gameLinks('gog:5', 'https://example.com').map((link) => link.key), ['website']);
});
