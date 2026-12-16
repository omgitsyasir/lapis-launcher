import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockStorage } from '../../src/lib/adapter/mock-storage.ts';
import {
  barSegments, formatShare, formatSize, MIN_SEGMENT, shares, STORAGE_ORDER, totalBytes, wholePercents,
} from '../../src/lib/storage-logic.ts';
import type { StorageUsage } from '../../src/lib/storage-types.ts';

const usage = (bytes: number[]): StorageUsage => ({
  measuredAt: '2026-12-16T10:00:00.000Z',
  categories: Object.fromEntries(
    STORAGE_ORDER.map((key, index) => [key, { bytes: bytes[index] ?? 0, items: 1 }]),
  ) as StorageUsage['categories'],
});

const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);

test('total and shares add up', () => {
  const u = usage([300, 100, 100, 0, 0, 0]);
  assert.equal(totalBytes(u), 500);
  assert.equal(shares(u).games, 60);
  assert.ok(Math.abs(sum(Object.values(shares(u))) - 100) < 1e-9);
});

test('bar segments sum to 100 and tiny categories stay visible', () => {
  const u = usage([412_600_000_000, 38_200_000_000, 24_000_000_000, 1_300_000_000, 880_000_000, 14_000_000]);
  const segments = barSegments(u);
  assert.equal(segments.length, 6);
  assert.ok(Math.abs(sum(segments.map((s) => s.percent)) - 100) < 1e-9);
  assert.ok(segments.every((s) => s.percent >= MIN_SEGMENT - 1e-9));
  assert.equal(segments.at(-1)?.percent, MIN_SEGMENT);
});

test('empty categories get no segment, and zero total gives an empty bar', () => {
  assert.deepEqual(barSegments(usage([0, 0, 0, 0, 0, 0])), []);
  assert.equal(shares(usage([0, 0, 0, 0, 0, 0])).games, 0);
  assert.deepEqual(barSegments(usage([5, 0, 0, 0, 0, 0])).map((s) => s.percent), [100]);
});

test('sizes and shares read as people expect', () => {
  assert.equal(formatSize(0), '0 KB');
  assert.equal(formatSize(1_300_000_000), '1.3 GB');
  assert.equal(formatShare(0), '0%');
  assert.equal(formatShare(0.2), '<1%');
  assert.equal(formatShare(78.4), '78%');
});

test('the mock clears media and finished transfers, nothing else', async () => {
  const api = createMockStorage({ games: () => [], saves: () => [] });
  const game = { state: 'Installed', installSizeBytes: 5_000_000_000 };
  const mock = createMockStorage({ games: () => [game] as never, saves: () => [] });
  const before = await mock.storageUsage();
  assert.equal(before.categories.games.bytes, 5_000_000_000);
  assert.ok(before.categories.media.bytes > 0);
  const after = await mock.clearStorage('media');
  assert.equal(after.categories.media.bytes, 0);
  assert.ok(after.categories.transfers.bytes > 0);
  assert.equal((await mock.clearStorage('transfers')).categories.transfers.bytes, 0);
  assert.equal((await api.storageUsage()).categories.games.bytes, 0);
});

test('whole percents always sum to 100', () => {
  for (const bytes of [[1, 1, 1, 0, 0, 0], [333, 333, 334, 0, 0, 0], [7, 11, 13, 17, 19, 23], [412, 38, 24, 1, 1, 0]]) {
    assert.equal(sum(Object.values(wholePercents(usage(bytes)))), 100);
  }
  assert.equal(sum(Object.values(wholePercents(usage([0, 0, 0, 0, 0, 0])))), 0);
});
