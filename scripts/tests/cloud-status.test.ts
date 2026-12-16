import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  cloudLabel, cloudState, cloudTileValue, relativeTime,
} from '../../src/lib/cloud-status.ts';
import type { GameSync } from '../../src/lib/sync-types.ts';

const NOW = Date.parse('2026-12-16T12:00:00Z');
const AT = '2026-12-16T11:56:00Z';
const sync = (state: GameSync['state'], lastSyncedAt?: string): GameSync => ({ state, lastSyncedAt, pendingOps: 0 });
const input = (over: { conflict?: boolean; sync?: GameSync | null; carriesSaves?: boolean }) =>
  ({ conflict: false, carriesSaves: true, ...over });

test('no remote with saves means off, whatever the record says', () => {
  assert.deepEqual(cloudState(input({ carriesSaves: false })), { kind: 'off' });
  assert.deepEqual(cloudState(input({ carriesSaves: false, sync: sync('synced', AT) })), { kind: 'off' });
});

test('a remote but no record, or a notSynced one, is notSynced', () => {
  assert.deepEqual(cloudState(input({})), { kind: 'notSynced' });
  assert.deepEqual(cloudState(input({ sync: null })), { kind: 'notSynced' });
  assert.deepEqual(cloudState(input({ sync: sync('notSynced') })), { kind: 'notSynced' });
});

test('a conflict wins over everything, even over off', () => {
  assert.deepEqual(cloudState(input({ conflict: true, sync: sync('syncing') })), { kind: 'conflict' });
  assert.deepEqual(cloudState(input({ conflict: true, carriesSaves: false })), { kind: 'conflict' });
  assert.deepEqual(cloudState(input({ sync: sync('conflict') })), { kind: 'conflict' });
});

test('syncing beats pending beats synced', () => {
  assert.deepEqual(cloudState(input({ sync: sync('syncing', AT) })), { kind: 'syncing' });
  assert.deepEqual(cloudState(input({ sync: sync('pending', AT) })), { kind: 'pending' });
  assert.deepEqual(cloudState(input({ sync: sync('synced', AT) })), { kind: 'synced', at: AT });
});

test('a missing or unparsable time reads as plain Synced', () => {
  assert.deepEqual(cloudState(input({ sync: sync('synced') })), { kind: 'synced' });
  const state = cloudState(input({ sync: sync('synced', 'not a date') }));
  assert.deepEqual(state, { kind: 'synced' });
  assert.equal(cloudLabel(state, NOW), 'Synced');
  assert.equal(cloudLabel({ kind: 'synced', at: 'not a date' }, NOW), 'Synced');
});

test('relative time buckets', () => {
  assert.equal(relativeTime('2026-12-16T11:59:30Z', NOW), 'just now');
  assert.equal(relativeTime('2026-12-16T11:56:00Z', NOW), '4 min ago');
  assert.equal(relativeTime('2026-12-16T09:00:00Z', NOW), '3 h ago');
  assert.equal(relativeTime('2026-12-14T11:00:00Z', NOW), '2 d ago');
  assert.equal(relativeTime('2026-12-17T11:00:00Z', NOW), 'just now');
});

test('chip labels', () => {
  assert.equal(cloudLabel({ kind: 'synced', at: AT }, NOW), 'Synced · 4 min ago');
  assert.equal(cloudLabel({ kind: 'syncing' }, NOW), 'Syncing');
  assert.equal(cloudLabel({ kind: 'pending' }, NOW), 'Waiting to sync');
  assert.equal(cloudLabel({ kind: 'conflict' }, NOW), 'Save conflict · resolve');
  assert.equal(cloudLabel({ kind: 'notSynced' }, NOW), 'Not synced');
  assert.equal(cloudLabel({ kind: 'off' }, NOW), 'Cloud saves off');
});

test('tile values', () => {
  assert.equal(cloudTileValue({ kind: 'synced', at: AT }, NOW), 'Synced 4 min ago');
  assert.equal(cloudTileValue({ kind: 'synced' }, NOW), 'Synced');
  assert.equal(cloudTileValue({ kind: 'pending' }, NOW), 'Waiting to sync');
  assert.equal(cloudTileValue({ kind: 'notSynced' }, NOW), 'Not synced');
  assert.equal(cloudTileValue({ kind: 'conflict' }, NOW), 'Conflict');
  assert.equal(cloudTileValue({ kind: 'off' }, NOW), 'Off');
});
