import assert from 'node:assert/strict';
import { test } from 'node:test';
import { MAX_COMPARE_ROWS, compareStats, formatSeconds } from '../../src/lib/friend-compare.ts';
import type { FriendStatsDoc } from '../../src/lib/friends-types.ts';
import type { StatsGame } from '../../src/lib/profile-types.ts';

const doc = (games: StatsGame[]): FriendStatsDoc => ({
  version: '1', issuedAtMs: 0, totalSeconds: 0, games, recent: [], receivedAtMs: 0,
});
const game = (canonicalId: string, seconds: number, extra: Partial<StatsGame> = {}): StatsGame => ({
  canonicalId, name: canonicalId.toUpperCase(), seconds, ...extra,
});

test('a friend without stats and no overlap are told apart', () => {
  const owned = new Set(['a']);
  assert.deepEqual(compareStats(doc([]), undefined, owned), { state: 'theyShareNoStats', rows: [] });
  assert.deepEqual(compareStats(doc([game('a', 1)]), doc([game('b', 1)]), owned), { state: 'noSharedGames', rows: [] });
  assert.deepEqual(compareStats(doc([]), doc([]), owned).state, 'noSharedGames');
});

test('a game is a row only when it is owned and in their stats', () => {
  const result = compareStats(undefined, doc([game('a', 10), game('b', 20), game('c', 5)]), new Set(['a', 'c', 'z']));
  assert.deepEqual(result.rows.map((row) => row.canonicalId), ['a', 'c']);
  assert.equal(result.state, 'ready');
});

test('my side comes from my stats, else an unknown side with no percent', () => {
  const mine = doc([game('a', 600, { achievements: { unlocked: 3, total: 4 } })]);
  const theirs = doc([game('a', 60, { achievements: { unlocked: 1, total: 3 } }), game('b', 90)]);
  const rows = compareStats(mine, theirs, new Set(['a', 'b'])).rows;
  const a = rows.find((row) => row.canonicalId === 'a');
  const b = rows.find((row) => row.canonicalId === 'b');
  assert.deepEqual(a?.mine, { seconds: 600, unlocked: 3, total: 4, percent: 75 });
  assert.deepEqual(a?.theirs, { seconds: 60, unlocked: 1, total: 3, percent: 33 });
  assert.deepEqual(b?.mine, { seconds: 0, unlocked: null, total: null, percent: null });
});

test('percent is null when the total is 0 or missing, and rounds otherwise', () => {
  const theirs = doc([
    game('a', 1, { achievements: { unlocked: 0, total: 0 } }),
    game('b', 1),
    game('c', 1, { achievements: { unlocked: 2, total: 3 } }),
  ]);
  const rows = compareStats(undefined, theirs, new Set(['a', 'b', 'c'])).rows;
  const by = (id: string) => rows.find((row) => row.canonicalId === id)?.theirs;
  assert.equal(by('a')?.percent, null);
  assert.equal(by('b')?.percent, null);
  assert.equal(by('c')?.percent, 67);
});

test('rows sort by combined seconds, then name, and lead compares seconds', () => {
  const mine = doc([game('a', 100), game('b', 50), game('c', 70)]);
  const theirs = doc([game('a', 10), game('b', 50), game('c', 40), game('d', 110)]);
  const rows = compareStats(mine, theirs, new Set(['a', 'b', 'c', 'd'])).rows;
  assert.deepEqual(rows.map((row) => row.canonicalId), ['a', 'c', 'd', 'b']);
  assert.deepEqual(rows.map((row) => row.lead), ['me', 'me', 'them', 'tie']);
  const tied = compareStats(doc([game('y', 5), game('x', 5)]), doc([game('y', 5), game('x', 5)]), new Set(['x', 'y'])).rows;
  assert.deepEqual(tied.map((row) => row.name), ['X', 'Y']);
});

test('rare unlocks carry mineHas from my rare list, or null without one', () => {
  const rare = [{ id: 'r1', name: 'Rare one', percent: 2 }, { id: 'r2', name: 'Rare two', percent: 5 }];
  const theirs = doc([game('a', 1, { rare }), game('b', 1, { rare })]);
  const mine = doc([game('a', 1, { rare: [{ id: 'r2', name: 'Rare two', percent: 5 }] }), game('b', 1)]);
  const rows = compareStats(mine, theirs, new Set(['a', 'b'])).rows;
  assert.deepEqual(rows.find((row) => row.canonicalId === 'a')?.rare.map((item) => item.mineHas), [false, true]);
  assert.deepEqual(rows.find((row) => row.canonicalId === 'b')?.rare.map((item) => item.mineHas), [null, null]);
});

test('rows are capped', () => {
  const ids = Array.from({ length: MAX_COMPARE_ROWS + 20 }, (_, i) => `g${i}`);
  const result = compareStats(undefined, doc(ids.map((id, i) => game(id, i))), new Set(ids));
  assert.equal(result.rows.length, MAX_COMPARE_ROWS);
});

test('formatSeconds', () => {
  assert.equal(formatSeconds(0), '0m');
  assert.equal(formatSeconds(45 * 60 + 59), '45m');
  assert.equal(formatSeconds(12 * 3600 + 5 * 60), '12h 05m');
});

test('names are cleaned, and the library title wins when the game is owned', () => {
  const evil = 'Ga\u202eme\u0007 One\u2066';
  const theirs = doc([
    game('a', 5, { name: evil, rare: [{ id: 'r', name: 'Ra\u202ere\u0000 one', percent: 2 }] }),
    game('b', 4, { name: 'Fallback\u200f name' }),
  ]);
  const rows = compareStats(undefined, theirs, new Set(['a', 'b']), new Map([['a', 'Game One']])).rows;
  assert.equal(rows[0]?.name, 'Game One');
  assert.equal(rows[0]?.rare[0]?.name, 'Rare one');
  assert.equal(rows[1]?.name, 'Fallback name');
  const raw = compareStats(undefined, theirs, new Set(['a'])).rows;
  assert.equal(raw[0]?.name, 'Game One');
});
