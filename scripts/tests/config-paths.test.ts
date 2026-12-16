import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockConfigPaths } from '../../src/lib/adapter/mock-config-paths.ts';
import {
  blankConfigPath, configPathProblem, MAX_CONFIG_PATHS, sameConfigPaths, wildFolder,
} from '../../src/lib/config-path-logic.ts';
import type { ConfigPathRule } from '../../src/lib/config-path-types.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const rule = (path: string, snapshot = false): ConfigPathRule => ({ path, snapshot });
const problem = (path: string, snapshot = false) => configPathProblem([rule(path, snapshot)]);

function host(state = 'Installed') {
  const games = [{ id: 'g', title: 'G', state } as GameEntity];
  const events: EngineEvent[] = [];
  const api = createMockConfigPaths({
    game: (id) => {
      const found = games.find((item) => item.id === id);
      if (!found) throw { code: 'game.notFound', message: 'No such game.' };
      return found;
    },
    emit: (event) => void events.push(event),
  });
  return { games, events, api };
}

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);

test('accepted: the engine examples, snapshotted or not', () => {
  for (const path of [
    '{InstallDir}/cfg/settings.ini', '{InstallDir}/cfg/*.ini', '%APPDATA%/Game/config.json',
    '~/.config/game/*.cfg',
  ]) {
    assert.equal(problem(path, true), null, path);
    assert.equal(problem(path), null, path);
  }
});

test('refused as invalidPattern, store variables naming config files', () => {
  for (const path of [
    '', '  ', 'cfg/settings.ini', '{InstallDir}/../x.ini', '{InstallDir}/**/x.ini', '{InstallDir}/cfg/',
    '{StoreUserId}/x.ini', '%APPDATA%/{StoreUserId}/x.ini',
  ]) {
    assert.equal(problem(path)?.code, 'rules.invalidPattern', path);
  }
  assert.match(problem('{StoreUserId}/x.ini')?.message ?? '', /store variables can't name config files/);
});

test('a snapshotted rule may have wildcards only in its file name', () => {
  assert.equal(wildFolder('{InstallDir}/profiles/*/settings.ini'), true);
  assert.equal(wildFolder('{InstallDir}/cfg/*.ini'), false);
  assert.equal(problem('{InstallDir}/profiles/*/settings.ini', true)?.code, 'rules.invalidPattern');
  assert.equal(problem('{InstallDir}/profiles/*/settings.ini', false), null);
});

test('too wide: a bare folder, a file name of only stars', () => {
  assert.equal(problem('%APPDATA%/*.ini')?.code, 'rules.tooWide');
  assert.equal(problem('{InstallDir}/*')?.code, 'rules.tooWide');
  assert.equal(problem('{InstallDir}/cfg/*')?.code, undefined);
});

test('count and duplicates', () => {
  const many = (n: number) => Array.from({ length: n }, (_, i) => rule(`{InstallDir}/cfg/${i}.ini`));
  assert.equal(configPathProblem(many(MAX_CONFIG_PATHS)), null);
  assert.equal(configPathProblem(many(MAX_CONFIG_PATHS + 1))?.code, 'rules.invalidPattern');
  const twice = [rule('{InstallDir}/a.ini'), rule('{InstallDir}/a.ini', true)];
  assert.equal(configPathProblem(twice)?.code, 'rules.invalidPattern');
  assert.match(configPathProblem(twice)?.message ?? '', /listed twice/);
});

test('blank and same', () => {
  assert.deepEqual(blankConfigPath(), { path: '', snapshot: false });
  const a = [rule('{InstallDir}/a.ini'), rule('{InstallDir}/b.ini', true)];
  assert.equal(sameConfigPaths(a, structuredClone(a)), true);
  assert.equal(sameConfigPaths(a, [a[1], a[0]]), false);
  assert.equal(sameConfigPaths(a, [a[0], rule('{InstallDir}/b.ini')]), false);
  assert.equal(sameConfigPaths(a, [a[0]]), false);
});

test('mock: set stores a copy, emits gameChanged and returns the game', async () => {
  const { games, events, api } = host();
  const rules = [rule('{InstallDir}/cfg/a.ini', true)];
  const saved = await api.setConfigPaths('g', rules);
  assert.deepEqual(saved.configPaths, rules);
  assert.deepEqual(games[0].configPaths, rules);
  rules[0].snapshot = false;
  assert.equal(games[0].configPaths?.[0].snapshot, true);
  assert.deepEqual(events, [{ type: 'gameChanged', gameId: 'g' }]);
});

test('mock: refusals use the engine codes', async () => {
  const { api } = host();
  assert.equal(await code(api.setConfigPaths('g', [rule('{InstallDir}/*')])), 'rules.tooWide');
  assert.equal(await code(api.setConfigPaths('g', [rule('x.ini')])), 'rules.invalidPattern');
  assert.equal(await code(api.setConfigPaths('nope', [])), 'game.notFound');
  assert.equal(await code(api.testConfigPath('g', rule('x.ini'))), 'rules.invalidPattern');
  assert.equal(await code(api.testConfigPath('nope', rule('{InstallDir}/a.ini'))), 'game.notFound');
  for (const state of ['Running', 'Suspended']) {
    assert.equal(await code(host(state).api.setConfigPaths('g', [])), 'game.running');
  }
});

test('mock: the dry run is deterministic', async () => {
  const { api, events } = host('Running');
  assert.deepEqual(await api.testConfigPath('g', rule('{InstallDir}/cfg/a.ini')), {
    matchedFiles: ['C:/Games/Preview/cfg/a.ini'], totalBytes: 2048,
  });
  assert.deepEqual(await api.testConfigPath('g', rule('{InstallDir}/cfg/*.ini')), {
    matchedFiles: ['C:/Games/Preview/cfg/a.ini', 'C:/Games/Preview/cfg/b.ini'], totalBytes: 3072,
  });
  const none = { matchedFiles: [], totalBytes: 0 };
  assert.deepEqual(await api.testConfigPath('g', rule('{InstallDir}/missing/a.ini')), none);
  assert.deepEqual(await api.testConfigPath('g', rule('%APPDATA%/Game/config.json')), none);
  assert.deepEqual(events, []);
});

test('beta.8 anchors: %DOCUMENTS%/My Games/*.ini is too wide, a game folder in it is not', () => {
  assert.equal(problem('%DOCUMENTS%/My Games/*.ini')?.code, 'rules.tooWide');
  assert.equal(problem('%PROGRAMDATA%/*.ini')?.code, 'rules.tooWide');
  assert.equal(problem('%DOCUMENTS%/My Games/Foo/*.ini'), null);
  assert.equal(problem('%DOCUMENTS%/My Games/Foo/settings.ini'), null);
});
