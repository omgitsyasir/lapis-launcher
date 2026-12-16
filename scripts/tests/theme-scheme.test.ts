import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockHostSettings } from '../../src/lib/adapter/mock-host-settings.ts';
import { fromHost, hasAppearance, toHostChanges } from '../../src/lib/theme/host-sync.ts';
import { defaultSettings, parseSettings } from '../../src/lib/theme/persist.ts';
import { PRESETS, presetsOf } from '../../src/lib/theme/presets.ts';
import { presetFor, resolveScheme, withPreset } from '../../src/lib/theme/scheme.ts';

test('resolveScheme follows the computer only for System', () => {
  assert.equal(resolveScheme('light', true), 'light');
  assert.equal(resolveScheme('dark', false), 'dark');
  assert.equal(resolveScheme('system', true), 'dark');
  assert.equal(resolveScheme('system', false), 'light');
});

test('every scheme has themes, and Lapis Light is one of the light ones', () => {
  assert.ok(presetsOf('dark').length >= 3);
  assert.deepEqual(presetsOf('light').map((p) => p.id), ['lapis-light', 'breeze']);
  assert.equal(PRESETS.length, presetsOf('dark').length + presetsOf('light').length);
});

test('each scheme remembers its own theme', () => {
  let memory = defaultSettings();
  memory = { ...memory, ...withPreset(memory, 'tokyo-night') };
  memory = { ...memory, ...withPreset(memory, 'breeze') };
  assert.equal(presetFor({ ...memory, scheme: 'dark' }, false).id, 'tokyo-night');
  assert.equal(presetFor({ ...memory, scheme: 'light' }, true).id, 'breeze');
  assert.equal(presetFor({ ...memory, scheme: 'system' }, true).id, 'tokyo-night');
  assert.equal(presetFor({ ...memory, scheme: 'system' }, false).id, 'breeze');
});

test('version 1 settings move to the slot of their scheme', () => {
  const dark = parseSettings({ preset: 'catppuccin', roundness: 12, uiScale: 110 });
  assert.equal(dark.scheme, 'dark');
  assert.equal(dark.darkPreset, 'catppuccin');
  assert.equal(dark.lightPreset, 'lapis-light');
  assert.equal(dark.roundness, 12);
  assert.equal(dark.uiScale, 110);

  const light = parseSettings({ preset: 'breeze', fontUi: 'oxanium', accentOverride: { h: 35, c: 0.15 } });
  assert.equal(light.scheme, 'light');
  assert.equal(light.lightPreset, 'breeze');
  assert.equal(light.darkPreset, 'lapis-oled');
  assert.equal(light.fontUi, 'oxanium');
  assert.deepEqual(light.accentOverride, { h: 35, c: 0.15 });
});

test('stored version 2 settings win over a stray preset, and bad values fall back', () => {
  const kept = parseSettings({ scheme: 'system', preset: 'breeze', darkPreset: 'amoled', lightPreset: 'breeze' });
  assert.equal(kept.scheme, 'system');
  assert.equal(kept.darkPreset, 'amoled');
  const bad = parseSettings({ scheme: 'sepia', darkPreset: 'breeze', lightPreset: 'nope', roundness: 99 });
  assert.equal(bad.scheme, 'dark');
  assert.equal(bad.darkPreset, 'lapis-oled');
  assert.equal(bad.lightPreset, 'lapis-light');
  assert.equal(bad.roundness, 16);
  assert.deepEqual(parseSettings(null), defaultSettings());
});

test('host sync carries appearance but not this device\'s switch', () => {
  const local = { ...defaultSettings(), appearanceSync: true, scheme: 'light' as const, roundness: 4 };
  const changes = toHostChanges(local);
  assert.equal('appearance.appearanceSync' in changes, false);
  assert.equal(changes['appearance.scheme'], 'light');
  assert.equal(hasAppearance(changes), true);
  assert.equal(hasAppearance({ other: 1 }), false);

  const pulled = fromHost({ ...changes, 'appearance.roundness': 12, 'appearance.uiScale': 'big' }, defaultSettings());
  assert.equal(pulled.scheme, 'light');
  assert.equal(pulled.roundness, 12);
  assert.equal(pulled.uiScale, 100);
  assert.equal(pulled.appearanceSync, false);
});

test('the mock host settings store sets and removes keys', async () => {
  const api = createMockHostSettings();
  assert.deepEqual(await api.hostSettings(), {});
  assert.deepEqual(await api.setHostSettings({ 'appearance.scheme': 'light', gone: 1 }), {
    'appearance.scheme': 'light',
    gone: 1,
  });
  assert.deepEqual(await api.setHostSettings({ gone: null }), { 'appearance.scheme': 'light' });
  await assert.rejects(api.setHostSettings([] as never), { code: 'hostSettings.invalid' });
});

test('"From the artwork" (no accent override) survives a trip through the host store', () => {
  const own = { ...defaultSettings(), accentOverride: { h: 35, c: 0.15 } };
  const changes = toHostChanges({ ...own, accentOverride: null });
  assert.notEqual(changes['appearance.accentOverride'], null);
  assert.equal(fromHost(changes, own).accentOverride, null);
  assert.deepEqual(fromHost(toHostChanges(own), defaultSettings()).accentOverride, { h: 35, c: 0.15 });
});
