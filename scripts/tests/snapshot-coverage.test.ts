import assert from 'node:assert/strict';
import { test } from 'node:test';
import { categoryLabel, entryCategories, lineageNote, snapshotCoverage } from '../../src/lib/snapshot-coverage.ts';
import { mockSaves } from '../../src/lib/mock/activity.ts';

const kinds = (items: { kind: string }[]) => items.map((item) => item.kind);

test('coverage: saves always, config only for a snapshotted rule, emulator when bound', () => {
  assert.deepEqual(snapshotCoverage({}, false), [{ kind: 'saves', label: 'Saves' }]);
  const off = [{ path: '{InstallDir}/a.ini', snapshot: false }];
  assert.deepEqual(kinds(snapshotCoverage({ configPaths: off }, false)), ['saves']);
  const on = [...off, { path: '{InstallDir}/b.ini', snapshot: true }];
  assert.deepEqual(kinds(snapshotCoverage({ configPaths: on }, false)), ['saves', 'config']);
  const all = snapshotCoverage({ configPaths: on }, true);
  assert.deepEqual(kinds(all), ['saves', 'config', 'emulator']);
  assert.deepEqual(all.map((item) => item.label), ['Saves', 'Config', 'Emulator saves']);
  assert.deepEqual(kinds(snapshotCoverage({}, true)), ['saves', 'emulator']);
});

test('lineage note: newly covered is reworded, others pass through', () => {
  assert.equal(lineageNote('newly covered'), 'New files covered (baseline, not a change)');
  assert.equal(lineageNote('restored'), 'restored');
  assert.equal(lineageNote(null), null);
});

test('category labels and per-entry categories with the per-game fallback', () => {
  assert.deepEqual((['save', 'config', 'emulator'] as const).map(categoryLabel), ['Saves', 'Config', 'Emulator saves']);
  const fallback = snapshotCoverage({}, false);
  const own = entryCategories({ categories: ['save', 'emulator'] }, fallback);
  assert.equal(own.inferred, false);
  assert.deepEqual(own.items, [{ kind: 'saves', label: 'Saves' }, { kind: 'emulator', label: 'Emulator saves' }]);
  const none = entryCategories({ categories: [] }, fallback);
  assert.deepEqual([none.inferred, none.items], [true, fallback]);
  assert.equal(entryCategories({} as { categories: [] }, fallback).inferred, true);
});

test('mock saves carry categories, one of them empty to show the fallback', () => {
  const found = mockSaves().map((entry) => entry.categories);
  assert.ok(found.some((c) => c.length === 1 && c[0] === 'save'));
  assert.ok(found.some((c) => c.join() === 'save,config'));
  assert.ok(found.some((c) => c.length === 0));
});
