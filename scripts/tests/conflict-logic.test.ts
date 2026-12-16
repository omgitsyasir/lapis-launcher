import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  choices, choicesNote, describeSide, newerSide, otherName, playtimeText, sideViews, stepLabel, stepOrder,
} from '../../src/lib/conflict-logic.ts';
import type { ConflictSide, SyncConflict } from '../../src/lib/sync-types.ts';

const NOW = Date.parse('2026-12-16T12:00:00Z');

const side = (over: Partial<ConflictSide>): ConflictSide => ({
  side: 'local', saveId: 's', deviceId: 'd', deviceName: 'Desktop', savedAt: '2026-12-16T08:00:00Z',
  sizeBytes: 14_200_000, playtimeSeconds: 41_400, ...over,
});
const conflict = (over: Partial<SyncConflict> = {}): SyncConflict => ({
  id: 'c1', dataset: 'saves', gameId: 'g', detectedAt: '2026-12-16T10:00:00Z',
  sides: [
    side({}),
    side({ side: 'remote', deviceName: 'Steam Deck', savedAt: '2026-12-16T10:00:00Z', sizeBytes: 13_900_000, playtimeSeconds: 39_000 }),
  ],
  ...over,
});

test('the later saved side is the newer one; a tie or a missing side has none', () => {
  assert.equal(newerSide(conflict()), 'remote');
  const swapped = conflict({ sides: [side({ savedAt: '2026-12-16T11:00:00Z' }), conflict().sides[1]!] });
  assert.equal(newerSide(swapped), 'local');
  const tie = conflict({ sides: [side({}), side({ side: 'remote' })] });
  assert.equal(newerSide(tie), null);
  assert.equal(newerSide(conflict({ sides: [side({})] })), null);
});

test('sides read as this device and the other, with time, playtime and size', () => {
  const [local, remote] = sideViews(conflict(), NOW);
  assert.equal(local?.title, 'This device');
  assert.equal(local?.relative, '4 h ago');
  assert.equal(local?.playtime, '11h 30m');
  assert.equal(local?.size, '14.2 MB');
  assert.equal(local?.newer, false);
  assert.equal(remote?.title, 'Steam Deck');
  assert.equal(remote?.relative, '2 h ago');
  assert.equal(remote?.playtime, '10h 50m');
  assert.equal(remote?.newer, true);
});

test('unknown playtime, name and time degrade without breaking', () => {
  assert.equal(playtimeText(null), null);
  assert.equal(playtimeText(120), '2m');
  const view = describeSide(side({ side: 'remote', deviceName: null, savedAt: 'nope', playtimeSeconds: null }), false, NOW);
  assert.equal(view.title, 'Another device');
  assert.equal(view.relative, 'Unknown time');
  assert.equal(view.absolute, 'nope');
  assert.equal(view.playtime, null);
});

test('the three choices, named for the other device', () => {
  assert.deepEqual(choices(conflict()).map((item) => [item.choice, item.label]), [
    ['keepLocal', "Keep this device's"],
    ['keepRemote', "Keep Steam Deck's"],
    ['keepBoth', 'Keep both'],
  ]);
  const nameless = conflict({ sides: [side({}), side({ side: 'remote', deviceName: '  ' })] });
  assert.equal(otherName(nameless), 'the other device');
});

test('the hint says no choice deletes a save, and what keep both does', () => {
  const note = choicesNote(conflict());
  assert.match(note, /^The save you don't pick stays in Save history/);
  assert.match(note, /Keep both plays on with this device's and names Steam Deck's there/);
  assert.doesNotMatch(note, /Both are kept/);
});

test('conflicts of a game are stepped oldest first, ties by id', () => {
  const list = [
    conflict({ id: 'b', detectedAt: '2026-12-16T09:00:00Z' }),
    conflict({ id: 'c', detectedAt: '2026-12-16T08:00:00Z' }),
    conflict({ id: 'a', detectedAt: '2026-12-16T09:00:00Z' }),
  ];
  assert.deepEqual(stepOrder(list).map((item) => item.id), ['c', 'a', 'b']);
  assert.deepEqual(list.map((item) => item.id), ['b', 'c', 'a']);
});

test('the step label shows only with several conflicts', () => {
  assert.equal(stepLabel(0, 1), null);
  assert.equal(stepLabel(0, 2), '1 of 2');
  assert.equal(stepLabel(1, 2), '2 of 2');
});
