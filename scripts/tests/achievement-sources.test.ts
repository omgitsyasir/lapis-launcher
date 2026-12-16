import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockAchievements } from '../../src/lib/adapter/mock-achievements.ts';
import {
  blankSource, formatName, patternProblem, sameSources, sourceProblem, tooWide,
} from '../../src/lib/achievement-source-logic.ts';
import type { AchievementSource } from '../../src/lib/achievement-types.ts';
import { ACHIEVEMENT_FORMATS } from '../../src/lib/mock/achievement-formats.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const IDS = ACHIEVEMENT_FORMATS.map((format) => format.id);
const rule = (path: string, format = 'gse'): AchievementSource => ({ path, format });

function host(state = 'Installed') {
  const games = [{ id: 'g', title: 'G', state } as GameEntity];
  const events: EngineEvent[] = [];
  const api = createMockAchievements({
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

test('formats: the five built-ins in the engine order, each with usual places', async () => {
  const { api } = host();
  const formats = await api.achievementFormats();
  assert.deepEqual(formats.map((f) => f.id), ['gse', 'codex', 'rune', 'onlineFix', 'ali213']);
  assert.ok(formats.every((f) => f.displayName && f.defaultPaths.length > 0));
  assert.equal(formatName(formats, 'codex'), 'CODEX');
  assert.equal(formatName(formats, 'nope'), 'nope');
  assert.deepEqual(blankSource(formats), { path: '', format: 'gse' });
});

test('every built-in default path is itself an acceptable rule', () => {
  for (const format of ACHIEVEMENT_FORMATS) {
    for (const path of format.defaultPaths) {
      assert.equal(sourceProblem([rule(path, format.id)], IDS), null, path);
    }
  }
});

test('pattern problems: invalid patterns and too-wide ones are told apart', () => {
  for (const path of ['{InstallDir}/../x', '{InstallDir}/**/x.ini', '{InstallDir}/a/', '', '  ',
    'relative/x.ini', '*/x.ini', '{InstallDir}', '{InstallDir}//x', `{InstallDir}/${'a'.repeat(1030)}`]) {
    assert.equal(sourceProblem([rule(path)], IDS)?.code, 'rules.invalidPattern', path);
  }
  for (const path of ['%APPDATA%/*/achievements.json', '{InstallDir}/*/x.ini', '%USERPROFILE%/Documents/*/x.ini']) {
    assert.equal(sourceProblem([rule(path)], IDS)?.code, 'rules.tooWide', path);
  }
  assert.equal(sourceProblem([rule('{InstallDir}/a.ini')], IDS), null);
  assert.equal(sourceProblem([rule('C:/Games/x/a.ini')], IDS), null);
  assert.equal(patternProblem('~/saves/a.json'), null);
  assert.equal(tooWide('{InstallDir}/a.ini'), false);
  assert.equal(sourceProblem([rule('{InstallDir}/a.ini', 'zzz')], IDS)?.code, 'achievements.unknownFormat');
  const many = Array.from({ length: 33 }, (_, i) => rule(`{InstallDir}/${i}.ini`));
  assert.equal(sourceProblem(many, IDS)?.code, 'rules.invalidPattern');
  assert.equal(sourceProblem(many.slice(0, 32), IDS), null);
});

test('mock: unknown format, invalid and too-wide rules are refused with the engine codes', async () => {
  const { api, events } = host();
  assert.equal(await code(api.setAchievementSources('g', [rule('{InstallDir}/a', 'zzz')])), 'achievements.unknownFormat');
  assert.equal(await code(api.setAchievementSources('g', [rule('{InstallDir}/../x')])), 'rules.invalidPattern');
  assert.equal(await code(api.setAchievementSources('g', [rule('%APPDATA%/*/achievements.json')])), 'rules.tooWide');
  assert.equal(await code(api.setAchievementSources('nope', [])), 'game.notFound');
  assert.equal(await code(api.testAchievementSource('g', rule('', 'gse'))), 'rules.invalidPattern');
  assert.deepEqual(events, []);
});

test('mock: set stores the rules on the game and says so', async () => {
  const { api, games, events } = host();
  const rules = [rule('{InstallDir}/a/achievements.json'), rule('C:/x/y.ini', 'codex')];
  const game = await api.setAchievementSources('g', rules);
  assert.deepEqual(game.achievementSources, rules);
  assert.deepEqual(games[0]?.achievementSources, rules);
  assert.deepEqual(events, [{ type: 'gameChanged', gameId: 'g' }]);
  assert.ok(sameSources(rules, structuredClone(rules)));
  assert.ok(!sameSources(rules, rules.slice(0, 1)));
  assert.deepEqual((await api.setAchievementSources('g', [])).achievementSources, []);
});

test('mock: the dry run is deterministic', async () => {
  const { api } = host();
  const found = await api.testAchievementSource('g', rule('{InstallDir}/saves/*/achievements.json'));
  assert.equal(found.matchedFiles.length, 1);
  assert.deepEqual([found.parsed, found.unlocked, found.error], [12, 3, undefined]);
  const codex = await api.testAchievementSource('g', rule('{InstallDir}/a/achievements.ini', 'codex'));
  assert.equal(codex.parsed, 12);
  const none = await api.testAchievementSource('g', rule('{InstallDir}/a.ini', 'rune'));
  assert.deepEqual(none, { matchedFiles: [], parsed: 0, unlocked: 0 });
  const broken = await api.testAchievementSource('g', rule('{InstallDir}/broken/a.json'));
  assert.equal(broken.error?.code, 'achievements.sourceUnreadable');
  assert.equal(broken.matchedFiles.length, 1);
});

test('beta.8 anchors: the folder an anchor stands for decides, and the new shared folders', () => {
  for (const path of ['%DOCUMENTS%/My Games/*.json', '%PROGRAMDATA%/*/achievements.json', '%PUBLIC%/Documents/*/a.json',
    '$XDG_CACHE_HOME/*/a.json', '%USERPROFILE%/.cache/*/a.json']) {
    assert.equal(sourceProblem([rule(path)], IDS)?.code, 'rules.tooWide', path);
  }
  for (const path of ['%DOCUMENTS%/My Games/Foo/a.json', '%PROGRAMDATA%/Foo/achievements.json',
    '%PUBLIC%/Documents/Steam/CODEX/a.json']) {
    assert.equal(sourceProblem([rule(path)], IDS), null, path);
  }
});

test('setAchievementSources is allowed while the game runs, as in core (the watcher rereads them)', async () => {
  for (const state of ['Running', 'Suspended']) {
    const { api, games, events } = host(state);
    const stored = await api.setAchievementSources('g', [rule('{InstallDir}/a.json')]);
    assert.deepEqual(stored.achievementSources, [rule('{InstallDir}/a.json')]);
    assert.deepEqual(games[0]?.achievementSources, [rule('{InstallDir}/a.json')]);
    assert.deepEqual(events, [{ type: 'gameChanged', gameId: 'g' }]);
  }
  assert.equal(await code(host('Running').api.setAchievementSources('g', [rule('x')])), 'rules.invalidPattern');
});
