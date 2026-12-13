import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  candidateArt, hideInstalled, matchLocal, parseRecent, pushRecent, removeRecent, tintFor,
} from '../../src/lib/search-logic.ts';
import type { Candidate } from '../../src/lib/search-types.ts';

const cand = (inLibrary: string | null, art: Candidate['artwork'] = {}): Candidate => ({
  canonicalId: `steam:${inLibrary}`, title: 't', releaseYear: null, tags: [], artwork: art,
  shortDescription: null, inLibrary,
});

test('pushRecent', () => {
  assert.deepEqual(pushRecent(['a'], '  '), ['a']);
  assert.deepEqual(pushRecent(['a', 'b'], ' B '), ['B', 'a']);
  assert.deepEqual(pushRecent(['x'], 'y'), ['y', 'x']);
  const full = Array.from({ length: 10 }, (_, i) => `q${i}`);
  const next = pushRecent(full, 'new');
  assert.equal(next.length, 10);
  assert.equal(next[0], 'new');
  assert.equal(next.includes('q9'), false);
});

test('removeRecent and parseRecent', () => {
  assert.deepEqual(removeRecent(['a', 'b'], 'a'), ['b']);
  assert.deepEqual(parseRecent('nope'), []);
  assert.deepEqual(parseRecent({ a: 1 }), []);
  assert.deepEqual(parseRecent(['a', 3, '', null, 'b']), ['a', 'b']);
  assert.equal(parseRecent(Array.from({ length: 30 }, (_, i) => `q${i}`)).length, 10);
});

test('matchLocal', () => {
  const games = ['Terraria', 'Celeste', 'Hollow Celestial', 'Last Celeste'].map((title) => ({ title }));
  assert.deepEqual(matchLocal(games, 'cel').map((g) => g.title), ['Celeste', 'Hollow Celestial', 'Last Celeste']);
  assert.deepEqual(matchLocal(games, 'clst').map((g) => g.title), ['Celeste', 'Hollow Celestial', 'Last Celeste']);
  assert.deepEqual(matchLocal(games, 'rari').map((g) => g.title), ['Terraria']);
  assert.deepEqual(matchLocal(games, '   '), []);
  assert.equal(matchLocal(games, 'e', 2).length, 2);
  assert.deepEqual(matchLocal(games, 'zzz'), []);
});

test('hideInstalled', () => {
  const games = [
    { id: 'a', state: 'Installed' }, { id: 'b', state: 'Running' }, { id: 'c', state: 'Catalog' },
    { id: 'd', state: 'Available' },
  ];
  const list = [cand('a'), cand('b'), cand('c'), cand('d'), cand('gone'), cand(null)];
  assert.equal(hideInstalled(list, games, true).length, 4);
  assert.deepEqual(hideInstalled(list, games, true).map((c) => c.inLibrary), ['c', 'd', 'gone', null]);
  assert.equal(hideInstalled(list, games, false), list);
});

test('tintFor', () => {
  assert.equal(tintFor('1625'), tintFor('1625'));
  const ids = ['4166', '1684', '1654', '4136', '1667', '3942', '5350', '4004', '4342', '5716', '1719',
    '1721', '97376', '552282', '19', '21', '122', '9', '599', '597', '1664', '1625', '699', '701',
    '1774', '1662', '1716', '492'];
  const tints = ids.map(tintFor);
  assert.ok(tints.every((n) => Number.isInteger(n) && n >= 1 && n <= 8));
  assert.ok(new Set(tints).size >= 5);
});

test('candidateArt', () => {
  const art = { capsuleUrl: 'cap', coverUrl: 'cov', headerUrl: 'head', heroUrl: 'hero' };
  assert.equal(candidateArt(cand(null, art), 'cover'), 'cov');
  assert.equal(candidateArt(cand(null, art), 'wide'), 'hero');
  assert.equal(candidateArt(cand(null, { capsuleUrl: 'cap', headerUrl: 'head' }), 'cover'), 'cap');
  assert.equal(candidateArt(cand(null, { coverUrl: null, headerUrl: 'head' }), 'wide'), 'head');
  assert.equal(candidateArt(cand(null, { coverUrl: 'cov' }), 'wide'), 'cov');
  assert.equal(candidateArt(cand(null), 'cover'), null);
});
