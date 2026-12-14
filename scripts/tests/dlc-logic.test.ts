import assert from 'node:assert/strict';
import { test } from 'node:test';
import { activeChoice, choiceValue, mergeDlc, showDlcTab } from '../../src/lib/dlc-logic.ts';
import type { Dlc } from '../../src/lib/media-types.ts';
import type { DlcEntry } from '../../src/lib/version-types.ts';

const store = (appId: number, name: string): Dlc => ({
  appId, name, description: null, releaseDate: '2025-01-01', header: null,
});
const entry = (canonicalId: string | null, name: string, over: Partial<DlcEntry> = {}): DlcEntry => ({
  canonicalId, name, description: null, owned: true, installed: true, activeOverride: null, active: true,
  sizeBytes: null, releasedOn: null, header: null, ...over,
});

test('matches by steam id, then by name, each engine entry once', () => {
  const views = mergeDlc(
    [store(1, 'One'), store(2, 'Two'), store(3, 'Three'), store(4, 'Two')],
    [entry('steam:2', 'Other name'), entry(null, ' two '), entry('steam:9', 'three')],
  );
  assert.deepEqual(views.map((v) => v.key), ['p:1', 'p:2', 'p:3', 'p:4']);
  assert.equal(views[0]!.status, null);
  assert.equal(views[1]!.status?.dlcId, 'steam:2');
  // Three matches 'three' by name; the other 'Two' takes the unused null-id entry.
  assert.equal(views[2]!.status?.dlcId, 'steam:9');
  assert.equal(views[3]!.status?.dlcId, null);
});

test('provider-only items have no status; engine-only ones are appended', () => {
  const views = mergeDlc([store(1, 'One')], [entry('steam:5', 'Five', { releasedOn: '2024-05-06T00:00:00Z' }), entry(null, 'Six')]);
  assert.equal(views[0]!.status, null);
  assert.deepEqual(views.slice(1).map((v) => [v.key, v.releaseDate]), [['e:steam:5', '2024-05-06'], ['e:1', null]]);
  assert.equal(views[2]!.status?.dlcId, null);
});

test('engine headers need a loadable url', () => {
  const header = (remoteUrl: string | null) => ({ remoteUrl }) as DlcEntry['header'];
  const [a, b, c] = mergeDlc([], [
    entry('steam:1', 'A', { header: header('https://cdn.example/a.jpg') }),
    entry('steam:2', 'B', { header: header('asset://localhost/b.jpg') }),
    entry('steam:3', 'C', { header: header(null) }),
  ]);
  assert.equal(a!.header, null);
  assert.equal(b!.header, 'asset://localhost/b.jpg');
  assert.equal(c!.header, null);
});

test('status carries the override and active', () => {
  const [view] = mergeDlc([], [entry('steam:1', 'A', { activeOverride: false, active: false, installed: true })]);
  assert.deepEqual(view!.status, { dlcId: 'steam:1', installed: true, active: false, override: false });
});

test('choices round trip', () => {
  for (const override of [null, true, false]) assert.equal(choiceValue(activeChoice(override)), override);
  assert.deepEqual([null, true, false].map(activeChoice), ['auto', 'on', 'off']);
});

test('the tab shows when either side has DLC', () => {
  assert.equal(showDlcTab(0, 0), false);
  assert.equal(showDlcTab(1, 0), true);
  assert.equal(showDlcTab(0, 2), true);
});
