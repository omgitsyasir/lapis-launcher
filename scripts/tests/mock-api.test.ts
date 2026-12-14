import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockProcessor } from '../../src/lib/adapter/mock-processor.ts';
import { createMockVersions, seedVersions } from '../../src/lib/adapter/mock-versions.ts';
import { processorFixture } from '../../src/lib/mock/compat-fixtures.ts';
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
  assert.equal(await code(api.setGameProcessor('a', on)), 'library.invalidProcessorTool');
  assert.equal(await code(api.setProcessorSettings({ tools: [{ ...tool, id: 'Bad Id' }] })), 'library.invalidProcessorTool');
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
});

test('versions: only the fixture game can be checked, and it has an update', async () => {
  const games = [base('ember-vault'), base('tidewake')];
  seedVersions(games);
  const api = createMockVersions(host(games));
  const check = await api.checkLatestVersion('ember-vault');
  assert.equal(check.latestBuildId, '4602');
  assert.equal(check.updateAvailable, true);
  assert.deepEqual(await api.checkLatestVersion('ember-vault'), check);
  assert.equal(await code(api.checkLatestVersion('tidewake')), 'metadata.noProvider');
  const same = await api.setInstalledVersion('ember-vault', { buildId: '4602', depots: [] });
  assert.equal(same.versionCheck?.updateAvailable, false);
  assert.equal(same.version?.source, 'manual');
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
