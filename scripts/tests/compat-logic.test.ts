import assert from 'node:assert/strict';
import { test } from 'node:test';
import { compatVerdict, emuLabel, featureRows, processorLabel } from '../../src/lib/compat-logic.ts';
import type { CompatProbe } from '../../src/lib/compat-types.ts';
import { menuItems } from '../../src/lib/game-menu.ts';

const probe = (extra: Partial<CompatProbe> = {}): CompatProbe => ({
  exeCandidates: [],
  steamworks: {
    dll: 'steam_api64.dll', dllVersion: null, sdkVersion: '1.57', interfaces: [],
    features: { achievements: true, cloud: false, richPresence: true, multiplayer: false },
    featureSource: 'dll', libraries: [],
  },
  antiCheat: [], launchers: [], willUseEmu: true, probedAt: null, ...extra,
});

test('verdict', () => {
  assert.equal(compatVerdict(null), 'unknown');
  assert.equal(compatVerdict(probe()), 'good');
  assert.equal(compatVerdict(probe({ antiCheat: ['EAC'], launchers: ['Uplay'] })), 'blocked');
  assert.equal(compatVerdict(probe({ launchers: ['Uplay'] })), 'limited');
  assert.equal(compatVerdict(probe({ steamworks: null })), 'limited');
  assert.equal(compatVerdict(probe({ willUseEmu: false })), 'limited');
});

test('feature rows are unknown without steamworks', () => {
  assert.deepEqual(featureRows(probe({ steamworks: null })).map((r) => r.ok), [null, null, null, null]);
  assert.deepEqual(featureRows(null).map((r) => r.ok), [null, null, null, null]);
  assert.deepEqual(
    featureRows(probe()).map((r) => [r.label, r.ok]),
    [['Achievements', true], ['Cloud/Saves', false], ['Rich Presence', true], ['Multiplayer', false]],
  );
});

test('processor label', () => {
  assert.deepEqual(
    (['applied', 'notNeeded', 'failed', 'off', 'pending'] as const).map(processorLabel),
    ['Applied', 'Not needed', 'Failed', 'Off', 'Pending'],
  );
  assert.equal(processorLabel(null), 'Unknown');
});

test('menu items and their disabled reasons', () => {
  const items = menuItems({ canUninstall: true, running: false });
  assert.deepEqual(items.map((i) => i.label), [
    'Edit', 'Refresh metadata', 'Re-scan game files', 'Verify files', 'Uninstall…',
  ]);
  const byId = Object.fromEntries(items.map((i) => [i.id, i]));
  assert.equal(byId.rescan!.disabled, true);
  assert.equal(byId.rescan!.reason, 'Needs an installed game folder');
  assert.equal(byId.verify!.reason, 'Available when a provider supports it');
  assert.equal(byId.edit!.disabled, false);
  const enabled = menuItems({ canUninstall: true, canRescan: true, canVerify: true, running: false });
  assert.equal(enabled.some((i) => i.disabled), false);
  const rescanOnly = Object.fromEntries(
    menuItems({ canUninstall: true, canRescan: true, running: false }).map((i) => [i.id, i]),
  );
  assert.equal(rescanOnly.rescan!.disabled, false);
  assert.equal(rescanOnly.rescan!.reason, null);
  assert.equal(rescanOnly.verify!.disabled, true);
});

test('uninstall is omitted when impossible and disabled while running', () => {
  assert.equal(menuItems({ canUninstall: false, running: false }).some((i) => i.id === 'uninstall'), false);
  const running = menuItems({ canUninstall: true, running: true }).find((i) => i.id === 'uninstall');
  assert.equal(running?.disabled, true);
});

test('protection overrides the emulator launch and the verdict', () => {
  const reasons = ['invasive DRM: Denuvo'];
  assert.equal(compatVerdict(probe(), reasons), 'blocked');
  assert.equal(compatVerdict(probe(), []), 'good');
  assert.equal(compatVerdict(null, reasons), 'unknown');
  assert.equal(emuLabel(probe(), reasons), 'No (protected)');
  assert.equal(emuLabel(probe()), 'Yes');
  assert.equal(emuLabel(probe({ willUseEmu: false })), 'No');
  assert.equal(emuLabel(null), 'Unknown');
});
