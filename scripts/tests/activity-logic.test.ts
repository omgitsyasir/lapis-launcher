import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ACTIVITY_LIMIT, recentActivity, whenText } from '../../src/lib/activity-logic.ts';
import type { SaveLineageEntry } from '../../src/lib/save-types.ts';

const NOW = Date.parse('2026-12-16T12:00:00Z');
const OFF = { kind: 'off' } as const;

const save = (id: string, recordedAt: string, extra: Partial<SaveLineageEntry> = {}): SaveLineageEntry => ({
  gameId: 'g', provider: 'p', saveId: id, parentSaveId: null, deviceId: null, savedAt: recordedAt,
  recordedAt, note: null, label: null, sizeBytes: null, conflict: false, categories: [], ...extra,
});

test('nothing at all gives no items', () => {
  assert.deepEqual(recentActivity({ saves: [], cloud: OFF, lastPlayed: null, now: NOW }), []);
});

test('newest first across kinds, with relative times and devices', () => {
  const items = recentActivity({
    saves: [save('a', '2026-12-16T11:00:00Z', { deviceId: 'D1' }), save('b', '2026-12-10T11:00:00Z', { label: 'Boss' })],
    cloud: { kind: 'synced', at: '2026-12-16T11:56:00Z' },
    lastPlayed: '2026-12-15T12:00:00Z',
    now: NOW,
    deviceName: (id) => (id === 'D1' ? 'Desktop' : null),
  });
  assert.deepEqual(items.map((item) => item.kind), ['sync', 'snapshot', 'played', 'snapshot']);
  assert.equal(items[0]?.when, '4 min ago');
  assert.equal(items[1]?.device, 'Desktop');
  assert.equal(items[3]?.text, 'Saved "Boss"');
});

test('a device with no known name is left out', () => {
  const [item] = recentActivity({ saves: [save('a', '2026-12-16T11:00:00Z', { deviceId: 'X' })], cloud: OFF, lastPlayed: null, now: NOW, deviceName: () => null });
  assert.equal(item?.device, null);
});

test('cloud that is not synced, bad dates and a missing last played are skipped', () => {
  const items = recentActivity({
    saves: [save('a', 'not a date')],
    cloud: { kind: 'syncing' },
    lastPlayed: 'nope',
    now: NOW,
  });
  assert.deepEqual(items, []);
});

test('capped at six, or at the limit given', () => {
  const saves = Array.from({ length: 10 }, (_, i) => save(String(i), `2026-12-${String(i + 1).padStart(2, '0')}T10:00:00Z`));
  const items = recentActivity({ saves, cloud: OFF, lastPlayed: null, now: NOW });
  assert.equal(items.length, ACTIVITY_LIMIT);
  assert.equal(items[0]?.at, '2026-12-10T10:00:00Z');
  assert.equal(recentActivity({ saves, cloud: OFF, lastPlayed: null, now: NOW, limit: 2 }).length, 2);
});

test('old items show a date', () => {
  assert.equal(whenText('2026-10-15T12:00:00Z', NOW), '15 Oct 2026');
  assert.equal(whenText('2026-12-14T12:00:00Z', NOW), '2 d ago');
});
