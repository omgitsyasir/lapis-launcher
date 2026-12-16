import assert from 'node:assert/strict';
import { test } from 'node:test';
import { railStatus } from '../../src/lib/rail-status.ts';

test('synced counts this device with the paired ones', () => {
  assert.deepEqual(railStatus({ deviceName: 'Desktop', pairedCount: 2, sync: 'synced' }), {
    text: 'Desktop · 3 devices synced',
    tone: 'ok',
  });
});

test('synced with nobody paired says so', () => {
  assert.deepEqual(railStatus({ deviceName: 'Desktop', pairedCount: 0, sync: 'synced' }), {
    text: 'Desktop · no other devices',
    tone: 'muted',
  });
});

test('sync off is muted', () => {
  assert.deepEqual(railStatus({ deviceName: 'Desktop', pairedCount: 3, sync: 'off' }), {
    text: 'Desktop · sync off',
    tone: 'muted',
  });
});

test('syncing and problem states', () => {
  assert.equal(railStatus({ deviceName: 'Desktop', pairedCount: 1, sync: 'syncing' }).tone, 'info');
  assert.equal(railStatus({ deviceName: 'Desktop', pairedCount: 1, sync: 'problem' }).tone, 'warn');
});

test('a blank or missing name falls back, and a bad count is clamped', () => {
  assert.equal(railStatus({ deviceName: '  ', pairedCount: 0, sync: 'off' }).text, 'This device · sync off');
  assert.equal(railStatus({ deviceName: null, pairedCount: -4, sync: 'synced' }).text, 'This device · no other devices');
});
