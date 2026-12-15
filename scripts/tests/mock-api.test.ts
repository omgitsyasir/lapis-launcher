import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockExtensionConfig } from '../../src/lib/adapter/mock-extension-config.ts';
import { createMockProcessor } from '../../src/lib/adapter/mock-processor.ts';
import { createMockVersions, seedVersions } from '../../src/lib/adapter/mock-versions.ts';
import { mockFeatures, processorFixture, suggestionsFor } from '../../src/lib/mock/compat-fixtures.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { mockRegistry, overlayDeclaration } from '../../src/lib/mock/registry.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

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

test('engine features: none by default, the URL param turns them on', async () => {
  assert.deepEqual(mockFeatures(''), { achievementSources: false, configPaths: false });
  assert.deepEqual(mockFeatures('?features=configPaths'), { achievementSources: false, configPaths: true });
  assert.deepEqual(mockFeatures('?features=achievementSources,configPaths'), {
    achievementSources: true, configPaths: true,
  });
  assert.deepEqual(mockFeatures('?mock=sample'), { achievementSources: false, configPaths: false });
});

test('save suggestions: a freshly added game gets the generic rows', async () => {
  const suggested = suggestionsFor('brand-new');
  assert.ok(suggested.rules.length >= 2);
  assert.ok(suggested.rules.some((rule) => rule.exists && rule.rule !== null));
});

function configApi() {
  const events: EngineEvent[] = [];
  const api = createMockExtensionConfig({
    overview: mockExtensions(), emit: (event) => void events.push(event),
  });
  return { api, events };
}

test('extension config: unknown ids and extensions without a schema are refused', async () => {
  const { api } = configApi();
  assert.equal(await code(api.extensionConfig('nope')), 'extension.notFound');
  assert.equal(await code(api.setExtensionConfig('nope', {})), 'extension.notFound');
  assert.equal(await code(api.setExtensionConfig('lapis-hud', {})), 'extension.noConfig');
  assert.deepEqual(await api.extensionConfig('lapis-hud'), { schema: null, value: {} });
});

test('extension config: defaults are filled in on read, ids match in any case', async () => {
  const { api } = configApi();
  const read = await api.extensionConfig('LAPIS-META-STEAM');
  assert.deepEqual(read.value, { language: 'en', includeAdult: false, maxResults: 20 });
  assert.deepEqual(Object.keys(read.schema?.properties ?? {}), ['webApiKey', 'language', 'includeAdult', 'maxResults']);
});

test('extension config: the engine words and pointers, nothing stored on failure, no event', async () => {
  const { api, events } = configApi();
  const bad = await api.setExtensionConfig('lapis-meta-steam', { maxResults: 99, webApiKey: 'nope', language: 'xx' })
    .then(() => null, (error: { code: string; message: string }) => error);
  assert.equal(bad?.code, 'extension.invalidConfig');
  assert.equal(
    bad?.message,
    "invalid config for extension 'lapis-meta-steam': /webApiKey: must match the pattern; /language: must be one of the listed values; /maxResults: must be at most 50",
  );
  assert.equal(await code(api.setExtensionConfig('lapis-meta-steam', { maxResults: 1.5 })), 'extension.invalidConfig');
  assert.equal((await api.extensionConfig('lapis-meta-steam')).value.maxResults, 20);
  assert.deepEqual(events, []);
});

test('extension config: a valid save strips the secret, keeps the rest and emits the event', async () => {
  const { api, events } = configApi();
  const key = 'a'.repeat(32);
  const saved = await api.setExtensionConfig('lapis-meta-steam', { webApiKey: key, maxResults: 7, language: 'de' });
  assert.deepEqual(saved.value, { language: 'de', includeAdult: false, maxResults: 7 });
  assert.equal('webApiKey' in (await api.extensionConfig('lapis-meta-steam')).value, false);
  assert.deepEqual(events, [{ type: 'extensionConfigChanged', id: 'lapis-meta-steam' }]);
});

test('mock overlay roles: the registry lists enabled packs with their role, disabled ones fall back', () => {
  const overview = mockExtensions();
  const registry = mockRegistry(overview);
  const find = (id: string) => overview.extensions.find((item) => item.id === id)!;
  const steam = registry.overlay.find((entry) => entry.extensionId === 'lapis-emu-steam');
  assert.deepEqual([steam?.role, steam?.emulates], ['emulator', 'steam']);
  assert.equal(registry.overlay.some((entry) => entry.extensionId === 'lapis-emu-epic'), false);
  assert.deepEqual(overlayDeclaration(find('lapis-emu-epic'), registry), { role: 'emulator', emulates: 'epic' });
  assert.deepEqual(overlayDeclaration(find('lapis-emu-steam'), registry), { role: 'emulator', emulates: 'steam' });
});
