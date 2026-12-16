import assert from 'node:assert/strict';
import { test } from 'node:test';
import { cloudLabel, cloudState, relativeTime } from '../../src/lib/cloud-status.ts';

const NOW = Date.parse('2026-12-16T12:00:00Z');

test('no record and no conflict means off', () => {
  assert.deepEqual(cloudState({ conflict: false }), { kind: 'off' });
  assert.deepEqual(cloudState({ conflict: false, sync: null }), { kind: 'off' });
});

test('a conflict wins over a sync record', () => {
  const sync = { status: 'synced' as const, at: '2026-12-16T11:00:00Z' };
  assert.deepEqual(cloudState({ conflict: true, sync }), { kind: 'conflict' });
  assert.deepEqual(cloudState({ conflict: true }), { kind: 'conflict' });
});

test('synced and syncing records', () => {
  const at = '2026-12-16T11:56:00Z';
  assert.deepEqual(cloudState({ conflict: false, sync: { status: 'synced', at } }), { kind: 'synced', at });
  assert.deepEqual(cloudState({ conflict: false, sync: { status: 'syncing', at } }), { kind: 'syncing' });
  assert.deepEqual(cloudState({ conflict: false, sync: { status: 'synced', at: null } }), { kind: 'synced' });
});

test('relative time buckets', () => {
  assert.equal(relativeTime('2026-12-16T11:59:30Z', NOW), 'just now');
  assert.equal(relativeTime('2026-12-16T11:56:00Z', NOW), '4 min ago');
  assert.equal(relativeTime('2026-12-16T09:00:00Z', NOW), '3 h ago');
  assert.equal(relativeTime('2026-12-14T11:00:00Z', NOW), '2 d ago');
  assert.equal(relativeTime('2026-12-17T11:00:00Z', NOW), 'just now');
});

test('labels', () => {
  assert.equal(cloudLabel({ kind: 'synced', at: '2026-12-16T11:56:00Z' }, NOW), 'Synced · 4 min ago');
  assert.equal(cloudLabel({ kind: 'syncing' }, NOW), 'Syncing');
  assert.equal(cloudLabel({ kind: 'conflict' }, NOW), 'Save conflict · resolve');
  assert.equal(cloudLabel({ kind: 'off' }, NOW), 'Cloud saves off');
});

test('an unparsable time reads as plain Synced', () => {
  const state = cloudState({ conflict: false, sync: { status: 'synced', at: 'not a date' } });
  assert.deepEqual(state, { kind: 'synced' });
  assert.equal(cloudLabel(state, NOW), 'Synced');
  assert.equal(cloudLabel({ kind: 'synced', at: 'not a date' }, NOW), 'Synced');
});
