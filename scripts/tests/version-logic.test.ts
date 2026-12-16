import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  checkErrorText, draftOf, snapshotToast, sourceLabel, toVersionInput, updateState, type VersionDraft,
} from '../../src/lib/version-logic.ts';
import type { GameVersion, VersionCheck } from '../../src/lib/version-types.ts';

const draft = (over: Partial<VersionDraft> = {}): VersionDraft => ({
  buildId: '4521', branch: '', label: '', depotsText: '', ...over,
});
const error = (over: Partial<VersionDraft>) => {
  const result = toVersionInput(draft(over));
  assert.equal(result.ok, false);
  return result.ok ? '' : result.error;
};

test('build id, branch and label', () => {
  assert.deepEqual(toVersionInput(draft({ buildId: ' v1.2_3-rc ' })), {
    ok: true, input: { buildId: 'v1.2_3-rc', branch: null, label: null, depots: [] },
  });
  assert.match(error({ buildId: 'x'.repeat(65) }), /^Build id: 1 to 64 letters, digits/);
  assert.match(error({ buildId: 'has space' }), /^Build id/);
  assert.match(error({ buildId: '  ' }), /^Build id/);
  const ok = toVersionInput(draft({ branch: ' beta ', label: ' 1.0 ' }));
  assert.deepEqual(ok.ok && [ok.input.branch, ok.input.label], ['beta', '1.0']);
  assert.match(error({ branch: 'a b' }), /^Branch/);
  assert.match(error({ label: 'a\u0007b' }), /^Label/);
  assert.match(error({ label: 'x'.repeat(65) }), /^Label/);
});

test('depots', () => {
  const ok = toVersionInput(draft({ depotsText: '620001 7000\n\n  620002  \n620003:9' }));
  assert.deepEqual(ok.ok && ok.input.depots, [
    { depotId: '620001', manifestId: '7000' },
    { depotId: '620002', manifestId: null },
    { depotId: '620003', manifestId: '9' },
  ]);
  assert.match(error({ depotsText: '1'.repeat(21) }), /Depot/);
  assert.match(error({ depotsText: '1 2 3' }), /Depot/);
  assert.match(error({ depotsText: '1 x' }), /manifest/);
  assert.match(error({ depotsText: '5 1\n5 2' }), /twice/);
  const many = Array.from({ length: 257 }, (_, i) => String(i + 1)).join('\n');
  assert.match(error({ depotsText: many }), /at most 256/);
  assert.equal(toVersionInput(draft({ depotsText: many.split('\n').slice(0, 256).join('\n') })).ok, true);
  assert.equal(toVersionInput(draft({ depotsText: '1'.repeat(20) })).ok, true);
});

test('draftOf round trips', () => {
  const version: GameVersion = {
    buildId: '1', branch: 'b', label: 'L', updatedAt: null, source: 'manual',
    depots: [{ depotId: '5', manifestId: '6' }, { depotId: '7', manifestId: null }],
  };
  const d = draftOf(version);
  assert.equal(d.depotsText, '5 6\n7');
  const back = toVersionInput(d);
  assert.deepEqual(back.ok && back.input.depots, version.depots);
  assert.deepEqual(draftOf(null), { buildId: '', branch: '', label: '', depotsText: '' });
});

test('update state', () => {
  const version = (buildId: string | null) => ({ buildId }) as GameVersion;
  const check = (latestBuildId: string, updateAvailable: boolean) =>
    ({ latestBuildId, updateAvailable }) as VersionCheck;
  assert.equal(updateState(version('1'), null), 'unchecked');
  assert.equal(updateState(null, check('2', true)), 'noInstalled');
  assert.equal(updateState(version(null), check('2', true)), 'noInstalled');
  assert.equal(updateState(version('1'), check('2', true)), 'updateAvailable');
  assert.equal(updateState(version('2'), check('2', false)), 'upToDate');
  assert.equal(updateState(version('2'), check('2', true)), 'updateAvailable');
  const loose = { latestBuildId: '3' } as VersionCheck;
  assert.equal(updateState(version('2'), loose), 'updateAvailable');
  assert.equal(updateState(version('3'), loose), 'upToDate');
});

test('check errors', () => {
  const text = "Your metadata provider can't report versions";
  assert.deepEqual(checkErrorText({ code: 'version.unsupported', message: 'x' }), { kind: 'unsupported', text });
  assert.deepEqual(checkErrorText({ code: 'metadata.noProvider', message: 'x' }), { kind: 'unsupported', text });
  assert.deepEqual(checkErrorText({ code: 'net.down', message: 'Offline' }), { kind: 'error', text: 'Offline' });
});

test('snapshot toasts and source labels', () => {
  const at = (change: 'noSaves' | 'firstSeen' | 'unchanged' | 'changedOutside') =>
    snapshotToast({ saveId: null, change, reason: 'preUpdate' });
  assert.equal(at('noSaves'), 'No saves to snapshot yet');
  assert.equal(at('unchanged'), 'These saves already have a snapshot');
  assert.equal(at('firstSeen'), 'Snapshot taken before updating');
  assert.equal(at('changedOutside'), 'Snapshot taken before updating');
  assert.deepEqual(['provider', 'manual', null].map((s) => sourceLabel(s as 'manual' | null)), [
    'Metadata provider', 'Set by hand', 'Unknown',
  ]);
});
