import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  createMockEmulator, PREPARE_NOTE, relinkDecision, TOO_OLD,
} from '../../src/lib/adapter/mock-emulator.ts';
import { createMockProcessor } from '../../src/lib/adapter/mock-processor.ts';
import { createMockVersions, seedVersions } from '../../src/lib/adapter/mock-versions.ts';
import { mockEmuPrepare } from '../../src/lib/mock/extension-configs.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { mockRegistry } from '../../src/lib/mock/registry.ts';
import { mockFeatures, processorFixture, suggestionsFor } from '../../src/lib/mock/compat-fixtures.ts';
import type { PlayInfo } from '../../src/lib/play-types.ts';
import type { EngineEvent, ExtensionsOverview, GameEntity } from '../../src/lib/types.ts';

const base = (id: string, installDir: string | null = `C:\\Games\\${id}`): GameEntity =>
  ({ id, state: 'Installed', installDir, title: id, capabilities: {} }) as GameEntity;

function host(games: GameEntity[]) {
  const events: EngineEvent[] = [];
  return {
    events,
    game: (id: string) => {
      const found = games.find((g) => g.id === id);
      if (!found) throw { code: 'game.notFound', message: 'No such game.' };
      return found;
    },
    emit: (event: EngineEvent) => void events.push(event),
    show: (g: GameEntity) => structuredClone(g),
  };
}

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);

const tool = { id: 'tool', name: 'Tool', path: 'C:/t.exe', args: '', outputPattern: '{exeName}', timeoutSec: 30 };

test('processor: settings start empty and a tool is needed to enable', async () => {
  const h = host([base('a')]);
  const api = createMockProcessor(h);
  assert.deepEqual(await api.processorSettings(), { tools: [] });
  const on = { enabled: true, toolId: 'tool', exe: null };
  assert.equal(await code(api.setGameProcessor('a', on)), 'processor.invalidConfig');
  assert.equal(await code(api.setProcessorSettings({ tools: [{ ...tool, id: 'Bad Id' }] })), 'processor.invalidTool');
  await api.setProcessorSettings({ tools: [tool] });
  const game = await api.setGameProcessor('a', on);
  assert.equal(game.processor?.status, 'pending');
  assert.equal(game.processor?.record, null);
  const disabled = await api.setGameProcessor('a', { enabled: false, toolId: null, exe: null });
  assert.equal(disabled.processor?.status, 'off');
  assert.equal(await code(api.setGameProcessor('missing', on)), 'game.notFound');
});

test('processor: a rerun emits started, finished and gameChanged with a fixed record', async () => {
  const h = host([base('a')]);
  const api = createMockProcessor(h);
  assert.equal(await code(api.rerunProcessor('a')), 'processor.notConfigured');
  await api.setProcessorSettings({ tools: [tool] });
  await api.setGameProcessor('a', { enabled: true, toolId: 'tool', exe: null });
  h.events.length = 0;
  const first = await api.rerunProcessor('a');
  assert.deepEqual(h.events.map((e) => e.type), ['processorStarted', 'processorFinished', 'gameChanged']);
  assert.deepEqual(h.events[0], { type: 'processorStarted', gameId: 'a', toolId: 'tool', trigger: 'rerun' });
  assert.equal(first.status, 'applied');
  assert.deepEqual(await api.rerunProcessor('a'), first);
  const cleared = await api.clearProcessorCache('a');
  assert.equal(cleared.processor?.record, null);
  assert.equal(cleared.processor?.status, 'pending');
  const off = createMockProcessor(host([base('b')]));
  assert.equal((await off.clearProcessorCache('b')).processor?.status, 'off');
  const away = createMockProcessor(host([base('c', null)]));
  await away.setProcessorSettings({ tools: [tool] });
  await away.setGameProcessor('c', { enabled: true, toolId: 'tool', exe: null });
  assert.equal(await code(away.rerunProcessor('c')), 'game.notInstalled');
});

test('processor fixtures are fixed', () => {
  assert.deepEqual(processorFixture('ember-vault'), processorFixture('ember-vault'));
  assert.equal(processorFixture('tidewake')?.status, 'off');
  assert.equal(processorFixture('nobody'), undefined);
  assert.equal(processorFixture('neon-courier')?.record?.message?.startsWith('The tool exited'), true);
});

test('processor: a failed re-run fixture carries a message; a bad exe is refused', async () => {
  const h = host([base('neon-courier'), base('a')]);
  const api = createMockProcessor(h);
  await api.setProcessorSettings({ tools: [tool] });
  await api.setGameProcessor('neon-courier', { enabled: true, toolId: 'tool', exe: null });
  const done = await api.rerunProcessor('neon-courier');
  assert.equal(done.status, 'failed');
  assert.ok(done.message);
  assert.equal(await code(api.setGameProcessor('a', { enabled: true, toolId: 'tool', exe: '../x.exe' })), 'processor.invalidConfig');
});

test('versions: ember-vault has an update, tidewake is current, neon-courier is unsupported', async () => {
  const games = [base('ember-vault'), base('tidewake'), base('neon-courier'), base('plain')];
  seedVersions(games);
  const api = createMockVersions(host(games));
  const check = await api.checkLatestVersion('ember-vault');
  assert.equal(check.latestBuildId, '4602');
  assert.equal(check.updateAvailable, true);
  assert.deepEqual(await api.checkLatestVersion('ember-vault'), check);
  assert.equal((await api.checkLatestVersion('tidewake')).updateAvailable, false);
  assert.equal(await code(api.checkLatestVersion('neon-courier')), 'version.unsupported');
  assert.equal(await code(api.checkLatestVersion('plain')), 'metadata.noProvider');
  const same = await api.setInstalledVersion('ember-vault', { buildId: '4602', depots: [] });
  assert.equal(same.versionCheck?.updateAvailable, false);
  assert.equal(same.version?.source, 'manual');
});

test('versions: only ember-vault has an update provider, and updating moves the build', async () => {
  const games = [base('ember-vault'), base('tidewake')];
  seedVersions(games);
  const api = createMockVersions(host(games));
  assert.equal(await api.updateProvider('ember-vault'), true);
  assert.equal(await api.updateProvider('tidewake'), false);
  assert.equal(await code(api.updateGame('tidewake')), 'version.noUpdater');
  const updated = await api.updateGame('ember-vault');
  assert.equal(updated.versionCheck?.updateAvailable, false);
  assert.equal(updated.version?.buildId, '4602');
  assert.equal(updated.version?.source, 'provider');
  assert.equal(await code(api.updateGame('ember-vault')), 'version.upToDate');
});

test('versions: build ids and reasons are checked as the engine does', async () => {
  const games = [base('a')];
  const api = createMockVersions(host(games));
  for (const buildId of ['', 'has space', 'x'.repeat(65)]) {
    assert.equal(await code(api.setInstalledVersion('a', { buildId, depots: [] })), 'version.invalid');
  }
  assert.equal(await code(api.setInstalledVersion('a', { buildId: '1', depots: [{ depotId: 'x', manifestId: null }] })), 'version.invalid');
  assert.equal(games[0]!.version, undefined);
  const set = await api.setInstalledVersion('a', { buildId: 'v1.2_3-rc', branch: ' beta ', depots: [] });
  assert.equal(set.version?.buildId, 'v1.2_3-rc');
  assert.equal(set.version?.branch, 'beta');
  assert.equal((await api.setInstalledVersion('a', null)).version, null);
  for (const reason of ['', 'Update', '1x', 'a-b', 'a'.repeat(33)]) {
    assert.equal(await code(api.snapshotBeforeUpdate('a', reason)), 'saves.invalidReason');
  }
  assert.equal((await api.snapshotBeforeUpdate('a', 'update')).reason, 'update');
  assert.equal((await api.snapshotBeforeUpdate('a', 'a'.repeat(32))).change, 'firstSeen');
});

test('versions: DLC active follows the override, else installed', async () => {
  const games = [base('saffron-skies')];
  seedVersions(games);
  const api = createMockVersions(host(games));
  const [installed, missing] = games[0]!.dlc!;
  assert.deepEqual([installed!.active, missing!.active], [true, false]);
  let game = await api.setDlcActive('saffron-skies', missing!.canonicalId!, true);
  assert.deepEqual([game.dlc![1]!.activeOverride, game.dlc![1]!.active], [true, true]);
  game = await api.setDlcActive('saffron-skies', installed!.canonicalId!, false);
  assert.deepEqual([game.dlc![0]!.activeOverride, game.dlc![0]!.active], [false, false]);
  game = await api.setDlcActive('saffron-skies', installed!.canonicalId!, null);
  assert.deepEqual([game.dlc![0]!.activeOverride, game.dlc![0]!.active], [null, true]);
  const [, , lantern] = game.dlc!;
  assert.deepEqual([lantern!.activeOverride, lantern!.active], [false, false]);
  game = await api.setDlcActive('saffron-skies', lantern!.canonicalId!, null);
  assert.deepEqual([game.dlc![2]!.activeOverride, game.dlc![2]!.active], [null, true]);
  assert.equal(await code(api.setDlcActive('saffron-skies', 'steam:1', true)), 'library.invalidDlc');
});

test('the new mock modules use no clock and no randomness', async () => {
  const { readFileSync } = await import('node:fs');
  for (const file of [
    'src/lib/adapter/mock-compat.ts', 'src/lib/adapter/mock-processor.ts', 'src/lib/adapter/mock-versions.ts',
    'src/lib/mock/compat-fixtures.ts', 'src/lib/mock/version-fixtures.ts',
  ]) {
    assert.doesNotMatch(readFileSync(file, 'utf8'), /Date\.now|Math\.random|new Date\(/, file);
  }
});

test('processor: a rerun follows the output pattern', async () => {
  const h = host([base('a')]);
  const api = createMockProcessor(h);
  const good = { ...tool, args: '"{input}" "{output}"', outputPattern: 'out/{exeName}' };
  const flat = { ...good, id: 'flat', outputPattern: '{exeName}' };
  await api.setProcessorSettings({ tools: [good, flat] });
  await api.setGameProcessor('a', { enabled: true, toolId: 'tool', exe: null });
  assert.equal((await api.rerunProcessor('a')).status, 'applied');
  await api.setGameProcessor('a', { enabled: true, toolId: 'flat', exe: null });
  const done = await api.rerunProcessor('a');
  assert.equal(done.status, 'notNeeded');
  assert.equal(done.message, 'the tool left the executable as it was');
});

test('engine features: achievement sources and config paths are always on', async () => {
  assert.deepEqual(mockFeatures(), { achievementSources: true, configPaths: true });
});

test('save suggestions: a freshly added game gets the generic rows', async () => {
  const suggested = suggestionsFor('brand-new');
  assert.ok(suggested.rules.length >= 2);
  assert.ok(suggested.rules.some((rule) => rule.exists && rule.rule !== null));
});

/** A host with one enabled emulator pack, `lapis-emu-steam` unless `packId` says otherwise. */
function emulatorHost(canonicalId: string, packId = 'lapis-emu-steam') {
  const game = {
    id: 'g', canonicalId, state: 'Installed', installDir: 'C:/G', title: 'G', capabilities: {},
  } as GameEntity;
  const events: EngineEvent[] = [];
  const overview = {
    errors: [],
    extensions: [{
      id: packId, version: '1.0.0', kind: 'Overlay', displayName: 'Steam emulator',
      enabled: true, isExecutable: true, folder: 'f', sourceKey: 'bundled', source: 'bundled',
      installedAt: '2026-01-01T00:00:00Z', provides: ['overlay:steam'], permissions: [], problem: null,
    }],
  } as unknown as ExtensionsOverview;
  const emulator = createMockEmulator({
    overview, game: () => game, emit: (event) => void events.push(event), role: () => 'plain',
    info: () => ({ overlayBlocked: [] }) as unknown as PlayInfo,
    relink: (target, to) => { target.canonicalId = to; },
  });
  return { game, events, emulator };
}

test('emulator: a prepare pack binds with no files and a note; the Epic stand-in is too old', () => {
  const host = emulatorHost('steam:480');
  assert.equal(mockEmuPrepare('lapis-emu-steam'), true);
  assert.equal(mockEmuPrepare('lapis-emu-epic'), false);
  assert.equal(mockEmuPrepare('lapis-hud'), false);
  const bound = host.emulator.bind('g', 'lapis-emu-steam', '480', true, false);
  assert.deepEqual(bound.binding?.files, []);
  assert.deepEqual(bound.binding?.notes, [PREPARE_NOTE]);
  assert.equal(bound.candidates[0]?.prepare, true);
});

test('emulator: a pack that does not prepare is unusable with the update message and is refused', () => {
  const host = emulatorHost('steam:480', 'lapis-emu-epic');
  const status = host.emulator.status('g');
  assert.equal(status.candidates[0]?.usable, false);
  assert.equal(status.candidates[0]?.problem, TOO_OLD);
  assert.throws(
    () => host.emulator.bind('g', 'lapis-emu-epic', '480', true, false),
    (error: { code: string; message: string }) =>
      error.code === 'emulator.packageTooOld' && error.message === TOO_OLD,
  );
  assert.equal(host.emulator.status('g').binding, null);
});

test('emulator: a prepare pack relinks a local game, refuses another steam id, relinks on request', () => {
  const local = emulatorHost('local:abc');
  const bound = local.emulator.bind('g', 'lapis-emu-steam', '480', true, false);
  assert.deepEqual(bound.binding?.files, []);
  assert.equal(local.game.canonicalId, 'steam:480');
  assert.deepEqual(local.events, [{ type: 'gameChanged', gameId: 'g' }]);

  const other = emulatorHost('steam:220');
  assert.throws(
    () => other.emulator.bind('g', 'lapis-emu-steam', '480', true, false),
    (error: { code: string; message: string }) =>
      error.code === 'emulator.appIdConflict' && error.message.includes('steam:220'),
  );
  assert.equal(other.game.canonicalId, 'steam:220');
  other.emulator.bind('g', 'lapis-emu-steam', '480', true, true);
  assert.equal(other.game.canonicalId, 'steam:480');
});

test('emulator: a bad app id is game.invalidId and the game is not relinked', () => {
  const local = emulatorHost('local:abc');
  for (const typed of ['abc', '0', '12345678901', '']) {
    assert.throws(
      () => local.emulator.bind('g', 'lapis-emu-steam', typed, true, true),
      (error: { code: string; message: string }) =>
        error.code === 'game.invalidId' && error.message === 'A Steam app id is 1 to 10 digits.',
      typed,
    );
  }
  assert.equal(local.game.canonicalId, 'local:abc');
  assert.deepEqual(local.events, []);
});

test('emulator: the relink decision covers keep, relink, conflict', () => {
  assert.deepEqual(relinkDecision('steam:480', 'steam', '480', false), { kind: 'keep' });
  assert.deepEqual(relinkDecision('local:a', 'steam', '480', false), { kind: 'relink', canonicalId: 'steam:480' });
  assert.deepEqual(relinkDecision('steam:220', 'steam', '480', false), { kind: 'conflict', existing: '220' });
  assert.deepEqual(relinkDecision('steam:220', 'steam', '480', true), { kind: 'relink', canonicalId: 'steam:480' });
});

test('mock registry: overlay entries carry prepare and prepareOptional, others carry none', () => {
  const registry = mockRegistry(mockExtensions());
  assert.ok(registry.overlay.length > 0);
  for (const entry of registry.overlay) {
    assert.equal(typeof entry.prepare, 'boolean', entry.key);
    assert.equal(entry.prepareOptional, false, entry.key);
  }
  for (const entry of [...registry.metadata, ...registry.acquisition, ...registry.companion]) {
    assert.equal('prepare' in entry, false, entry.key);
  }
  assert.equal(registry.overlay.find((entry) => entry.extensionId === 'lapis-emu-steam')?.prepare, true);
  assert.equal(registry.overlay.find((entry) => entry.extensionId === 'lapis-emu-steam')?.role, 'emulator');
});
