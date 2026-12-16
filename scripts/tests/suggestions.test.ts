import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockCompat } from '../../src/lib/adapter/mock-compat.ts';
import { PROBES } from '../../src/lib/mock/compat-fixtures.ts';
import { GENERIC_SETUP_PROBE } from '../../src/lib/mock/setup-fixtures.ts';
import { ruleSuggestionsFor, wantsWarning } from '../../src/lib/mock/rule-suggestions.ts';
import {
  addPick, fillSaveRule, inDraft, picksOf, stepSuggestions, warningText, type RuleDraft, type SuggestionPick,
} from '../../src/lib/suggestion-logic.ts';
import type { RuleSuggestions } from '../../src/lib/suggestion-types.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const suggestions: RuleSuggestions = {
  savePaths: [{ rule: { path: '%APPDATA%/G/saves', include: ['*.sav'] }, reason: 'Ludusavi manifest' }],
  achievementSources: [{ rule: { path: '{InstallDir}/a/achievements.json', format: 'gse' }, reason: 'found a' }],
  configPaths: [{ rule: { path: '{InstallDir}/cfg/s.ini', snapshot: false }, reason: 'config' }],
  warnings: [],
};

test('picksOf groups save, config, achievement and fills the save rule', () => {
  const rows = picksOf(suggestions);
  assert.deepEqual(rows.map((row) => row.kind), ['save', 'config', 'achievement']);
  assert.deepEqual(rows.map((row) => row.label), ['%APPDATA%/G/saves', '{InstallDir}/cfg/s.ini', '{InstallDir}/a/achievements.json']);
  assert.equal(rows[0].reason, 'Ludusavi manifest');
  const save = rows[0].pick;
  assert.equal(save.kind, 'save');
  assert.deepEqual(save.kind === 'save' && save.rule, {
    path: '%APPDATA%/G/saves', kind: 'File', os: [], workingDir: null, isRegex: false,
    include: ['*.sav'], recursive: true, store: null,
  });
  assert.equal(fillSaveRule({ path: 'x', recursive: false }).recursive, false);
});

test('addPick adds a copy once; inDraft matches by the documented fields', () => {
  const draft: RuleDraft = { savePaths: [], achievementSources: [], configPaths: [] };
  for (const row of picksOf(suggestions)) {
    assert.equal(inDraft(draft, row.pick), false);
    assert.equal(addPick(draft, row.pick), true);
    assert.equal(inDraft(draft, row.pick), true);
    assert.equal(addPick(draft, row.pick), false);
  }
  assert.equal(draft.savePaths?.length, 1);
  assert.equal(draft.achievementSources?.length, 1);
  assert.equal(draft.configPaths?.length, 1);
  const config = picksOf(suggestions)[1].pick as Extract<SuggestionPick, { kind: 'config' }>;
  assert.notEqual(draft.configPaths?.[0], config.rule);
  // Another format is another rule; a config path matches by path alone.
  const other: SuggestionPick = { kind: 'achievement', rule: { path: '{InstallDir}/a/achievements.json', format: 'codex' } };
  assert.equal(inDraft(draft, other), false);
  assert.equal(inDraft(draft, { kind: 'config', rule: { path: config.rule.path, snapshot: true } }), true);
  assert.equal(addPick({}, config), true);
});

test('warningText', () => {
  assert.equal(warningText([]), null);
  assert.equal(
    warningText(['wiki.unavailable', 'manifest.unavailable']),
    'Some sources could not be reached: wiki.unavailable, manifest.unavailable',
  );
});

const game = (over: Partial<GameEntity> = {}) =>
  ({ id: 'g', title: 'Some Game', canonicalId: 'steam:480', ...over }) as GameEntity;

test('mock suggestions are deterministic, steam games get a save rule', () => {
  const a = ruleSuggestionsFor(game(), '');
  assert.deepEqual(a, ruleSuggestionsFor(game(), ''));
  assert.equal(a.savePaths[0].rule.path, '%APPDATA%/SomeGame/saves');
  assert.equal(a.savePaths[0].reason, 'Ludusavi manifest');
  assert.equal(a.configPaths[0].reason, 'from the Steam store page');
  assert.equal(a.configPaths[1].rule.path, '{InstallDir}/cfg/settings.ini');
  assert.equal(ruleSuggestionsFor(game({ canonicalId: 'local:x' }), '').configPaths.length, 1);
  assert.equal(a.achievementSources[0].rule.format, 'gse');
  assert.deepEqual(a.warnings, []);
  assert.deepEqual(ruleSuggestionsFor(game({ canonicalId: 'local:x' }), '').savePaths, []);
  assert.deepEqual(ruleSuggestionsFor(game(), '?features=suggestWarn').warnings, ['wiki.unavailable']);
  assert.equal(wantsWarning('tidewake', ''), true);
});

test('mock suggestions omit rules the game already holds', () => {
  const held = game({
    savePaths: [{ path: '%APPDATA%/SomeGame/saves', kind: 'File', os: ['windows'], workingDir: null, isRegex: false, include: [], recursive: true, store: null }],
    achievementSources: [{ path: '{InstallDir}/steam_settings/saves/*/achievements.json', format: 'gse' }],
    configPaths: [
      { path: '{InstallDir}/cfg/settings.ini', snapshot: true },
      { path: '%LOCALAPPDATA%/SomeGame/settings.ini', snapshot: false },
    ],
  });
  const found = ruleSuggestionsFor(held, '');
  assert.deepEqual([found.savePaths, found.achievementSources, found.configPaths], [[], [], []]);
});

test('mock suggestRules: unknown game is game.notFound; the probe fixtures carry lists', async () => {
  const target = game();
  const events: EngineEvent[] = [];
  const api = createMockCompat({
    game: (id) => {
      if (id !== 'g') throw { code: 'game.notFound', message: 'No such game.' };
      return target;
    },
    emit: (event) => void events.push(event),
  });
  assert.equal((await api.suggestRules('g')).configPaths.length, 2);
  await assert.rejects(api.suggestRules('nope'), (error: { code: string }) => error.code === 'game.notFound');
  assert.deepEqual(events, []);
  assert.equal(PROBES['ember-vault'].suggestedAchievementSources?.length, 1);
  assert.equal(PROBES['ember-vault'].suggestedConfigPaths?.length, 1);
  assert.equal(GENERIC_SETUP_PROBE.suggestedConfigPaths?.[0].reason, 'config file next to the game executable');
  assert.deepEqual(GENERIC_SETUP_PROBE.suggestionWarnings, []);
});

test('wizard steps list suggestRules, and the probe only when it fails', async () => {
  const probe = {
    suggestedConfigPaths: [{ rule: { path: '{InstallDir}/p.ini', snapshot: false }, reason: 'probe' }],
    suggestedAchievementSources: [],
    suggestionWarnings: ['wiki.unavailable'],
  };
  let asked = 0;
  const ok = await stepSuggestions(async () => {
    asked += 1;
    return { ...suggestions, configPaths: [{ rule: { path: '%X%/h.ini', snapshot: false }, reason: 'from the Steam store page' }], warnings: ['a'] };
  }, probe);
  assert.equal(asked, 1);
  assert.deepEqual([ok.fromProbe, ok.configPaths[0].reason, ok.warnings], [false, 'from the Steam store page', ['a']]);
  assert.equal(ok.achievementSources.length, 1);
  const failed = await stepSuggestions(() => Promise.reject({ code: 'game.notFound', message: 'x' }), probe);
  assert.deepEqual([failed.fromProbe, failed.configPaths[0].reason, failed.warnings], [true, 'probe', ['wiki.unavailable']]);
  const none = await stepSuggestions(() => Promise.reject(new Error('x')), null);
  assert.deepEqual([none.configPaths, none.achievementSources, none.warnings], [[], [], []]);
});

test('addPick copies a rule held in a state proxy (structuredClone would throw)', () => {
  const draft: RuleDraft = { configPaths: [] };
  const rule = new Proxy({ path: '{InstallDir}/cfg/a.ini', snapshot: false }, {});
  assert.equal(addPick(draft, { kind: 'config', rule } as SuggestionPick), true);
  assert.deepEqual(draft.configPaths, [{ path: '{InstallDir}/cfg/a.ini', snapshot: false }]);
  assert.equal(addPick(draft, { kind: 'config', rule } as SuggestionPick), false);
});
