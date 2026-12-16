import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lineageNote, snapshotCoverage } from '../../src/lib/snapshot-coverage.ts';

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
