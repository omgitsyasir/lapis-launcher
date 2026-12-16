import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  buildApplyPlan, defaultExeChoice, processorOptions, rankCandidates, suggestionRows, toSaveRule,
  type ApplyInput,
} from '../../src/lib/auto-detect.ts';
import type { CompatProbe, SaveSuggestions, SuggestedRule } from '../../src/lib/compat-types.ts';
import type { LaunchAction, SavePathRule } from '../../src/lib/edit-types.ts';
import type { GameProcessor } from '../../src/lib/processor-types.ts';

const cand = (path: string, score: number) =>
  ({ path, score, reasons: [], productName: null, fileVersion: null, sizeBytes: 1 });
const probe = (...c: ReturnType<typeof cand>[]): CompatProbe => ({
  exeCandidates: c, steamworks: null, antiCheat: [], launchers: [], willUseEmu: false, probedAt: null,
});

const action = (executable: string, isPrimary: boolean, args: string[] = []): LaunchAction =>
  ({ name: 'Play', isPrimary, executable, arguments: args });

const rule = (path: string, kind: 'File' | 'Registry' = 'File'): SavePathRule =>
  ({ path, kind, os: ['windows'], workingDir: null, isRegex: false, include: [], recursive: true, store: null });

const suggested = (over: Partial<SuggestedRule> = {}): SuggestedRule => ({
  kind: 'save', os: 'windows', template: '{t}', rule: { path: 'C:/s' }, resolvedPath: 'C:/s',
  exists: true, skipped: null, ...over,
});

const base = (over: Partial<ApplyInput> = {}): ApplyInput => ({
  actions: [], savePaths: [], exe: null, actionName: '', argsText: '', suggestions: null,
  picked: [], processor: null, currentProcessor: undefined, ...over,
});

test('rankCandidates sorts by score then path and tolerates null', () => {
  const ranked = rankCandidates(probe(cand('b.exe', 10), cand('z.exe', 50), cand('a.exe', 10)));
  assert.deepEqual(ranked.map((c) => c.path), ['z.exe', 'a.exe', 'b.exe']);
  assert.deepEqual(rankCandidates(null), []);
});

test('defaultExeChoice keeps, picks the top, or gives null', () => {
  const p = probe(cand('a.exe', 1), cand('b.exe', 9));
  assert.deepEqual(defaultExeChoice(p, [action('x.exe', true)]), { kind: 'keep' });
  assert.deepEqual(defaultExeChoice(p, [action('x.exe', false)]), { kind: 'candidate', path: 'b.exe' });
  assert.deepEqual(defaultExeChoice(p, [{ name: 'Play', isPrimary: true }]), { kind: 'candidate', path: 'b.exe' });
  assert.equal(defaultExeChoice(probe(), []), null);
  assert.equal(defaultExeChoice(null, []), null);
});

test('suggestionRows marks selectable and default rows', () => {
  const s: SaveSuggestions = {
    source: null,
    rules: [
      suggested(),
      suggested({ exists: false, resolvedPath: 'C:/m' }),
      suggested({ rule: null, resolvedPath: null, skipped: 'No folder.' }),
    ],
  };
  const rows = suggestionRows(s);
  assert.deepEqual(rows.map((r) => [r.selectable, r.defaultOn]), [[true, true], [true, false], [false, false]]);
  assert.equal(rows[2]!.label, '{t}');
  assert.equal(rows[2]!.reason, 'No folder.');
  assert.deepEqual(suggestionRows(null), []);
});

test('toSaveRule fills defaults and needs a path', () => {
  assert.deepEqual(toSaveRule(suggested({ os: 'linux', rule: { path: 'p' } })), {
    path: 'p', kind: 'File', os: ['linux'], workingDir: null, isRegex: false, include: [],
    recursive: true, store: null,
  });
  const explicit = toSaveRule(suggested({ rule: { path: 'p', kind: 'Registry', os: ['windows'], recursive: false, include: ['*.sav'] } }));
  assert.equal(explicit?.kind, 'Registry');
  assert.equal(explicit?.recursive, false);
  assert.deepEqual(explicit?.include, ['*.sav']);
  assert.equal(toSaveRule(suggested({ rule: {} })), null);
  assert.equal(toSaveRule(suggested({ rule: null })), null);
});

test('processorOptions', () => {
  const tool = (id: string) => ({ id, name: id.toUpperCase(), path: 'p', args: '', outputPattern: '', timeoutSec: 1 });
  const on: GameProcessor = { enabled: true, toolId: 'b', exe: null, status: 'applied', record: null };
  assert.deepEqual(processorOptions(null, on), { configured: false, tools: [], enabled: false, toolId: null });
  const two = { tools: [tool('a'), tool('b')] };
  assert.deepEqual(processorOptions(two, on), {
    configured: true, tools: [{ id: 'a', name: 'A' }, { id: 'b', name: 'B' }], enabled: true, toolId: 'b',
  });
  assert.equal(processorOptions(two, { ...on, toolId: 'gone' }).toolId, 'a');
  assert.equal(processorOptions(two, undefined).enabled, false);
});

test('a new primary demotes the old one, drops a duplicate and parses quoted args', () => {
  const plan = buildApplyPlan(base({
    actions: [action('Old.exe', true), action('BIN\\New.exe', false)],
    exe: { kind: 'candidate', path: 'bin/new.exe' },
    actionName: ' Go ',
    argsText: '-w "C:\\My Games" x',
  }));
  assert.deepEqual(plan.actions, [
    { ...action('Old.exe', false) },
    {
      name: 'Go', executable: 'bin/new.exe', arguments: ['-w', 'C:\\My Games', 'x'], workingDir: null,
      isPrimary: true, os: [], arch: null, kind: 'game',
    },
  ]);
  assert.deepEqual(plan.summary, ['Play action: bin/new.exe']);
});

test('keep and unchanged choices leave the actions alone', () => {
  const current = [action('a.exe', true, ['-x'])];
  assert.equal(buildApplyPlan(base({ actions: current, exe: { kind: 'keep' } })).actions, null);
  assert.equal(buildApplyPlan(base({ actions: current, exe: null })).actions, null);
  const same = buildApplyPlan(base({ actions: current, exe: { kind: 'other', path: 'A.EXE' }, argsText: '-x' }));
  assert.equal(same.actions, null);
  const other = buildApplyPlan(base({ actions: current, exe: { kind: 'other', path: 'a.exe' }, argsText: '-y' }));
  assert.notEqual(other.actions, null);
  assert.equal(buildApplyPlan(base({ exe: { kind: 'candidate', path: 'n.exe' } })).actions?.[0]?.name, 'Play');
});

test('picked suggestions dedupe and ignore non-selectable rows', () => {
  const s: SaveSuggestions = {
    source: null,
    rules: [
      suggested({ rule: { path: 'C:\\S' } }),
      suggested({ rule: { path: 'C:/new' } }),
      suggested({ rule: null, skipped: 'no' }),
      suggested({ rule: { path: 'C:/new' } }),
    ],
  };
  const plan = buildApplyPlan(base({ savePaths: [rule('c:/s')], suggestions: s, picked: [0, 1, 2, 3, 9] }));
  assert.deepEqual(plan.savePaths?.map((r) => r.path), ['c:/s', 'C:/new']);
  assert.deepEqual(plan.summary, ['Add 1 save location']);
  assert.equal(buildApplyPlan(base({ savePaths: [rule('c:/s')], suggestions: s, picked: [0, 2] })).savePaths, null);
  assert.equal(buildApplyPlan(base({ suggestions: s, picked: [] })).savePaths, null);
});

test('processor plans', () => {
  const now: GameProcessor = { enabled: true, toolId: 'a', exe: 'x.exe', status: 'applied', record: null };
  const tools = [{ id: 'a', name: 'Tool A' }, { id: 'b', name: 'Tool B' }];
  assert.equal(buildApplyPlan(base({ processor: { enabled: true, toolId: 'a' }, currentProcessor: now })).processor, null);
  const change = buildApplyPlan(base({ processor: { enabled: true, toolId: 'b' }, currentProcessor: now, tools }));
  assert.deepEqual(change.processor, { enabled: true, toolId: 'b', exe: 'x.exe' });
  assert.deepEqual(change.summary, ['Executable Processor: on (Tool B)']);
  const off = buildApplyPlan(base({ processor: { enabled: false, toolId: 'b' }, currentProcessor: now }));
  assert.deepEqual(off.processor, { enabled: false, toolId: 'a', exe: 'x.exe' });
  assert.deepEqual(off.summary, ['Executable Processor: off']);
  assert.equal(buildApplyPlan(base({ processor: { enabled: true, toolId: null } })).processor, null);
  assert.equal(buildApplyPlan(base({ processor: { enabled: false, toolId: null } })).processor, null);
  assert.deepEqual(buildApplyPlan(base({ processor: { enabled: true, toolId: 'a' }, tools })).processor,
    { enabled: true, toolId: 'a', exe: null });
});

test('nothing to change', () => {
  assert.deepEqual(buildApplyPlan(base()).summary, ['Nothing to change']);
});

test('plan: config paths are null when unchanged or not given, set and summarised when changed', () => {
  const rules = [{ path: '{InstallDir}/a.ini', snapshot: true }];
  assert.equal(buildApplyPlan(base()).configPaths, null);
  assert.equal(buildApplyPlan(base({ configPaths: rules, currentConfigPaths: rules })).configPaths, null);
  const changed = buildApplyPlan(base({ configPaths: rules, currentConfigPaths: [] }));
  assert.deepEqual(changed.configPaths, rules);
  assert.ok(changed.summary.includes('Config files: 1'));
});

test('plan: achievement sources are null when unchanged or not given, set and summarised when changed', () => {
  const rules = [{ path: '{InstallDir}/a.ini', format: 'codex' }];
  assert.equal(buildApplyPlan(base()).achievementSources, null);
  assert.equal(
    buildApplyPlan(base({ achievementSources: rules, currentAchievementSources: rules })).achievementSources,
    null,
  );
  const changed = buildApplyPlan(base({ achievementSources: rules, currentAchievementSources: [] }));
  assert.deepEqual(changed.achievementSources, rules);
  assert.ok(changed.summary.includes('Achievement sources: 1'));
});

test('suggestionRows: provider defaults to PCGamingWiki; a too-wide rule starts unticked but stays selectable', () => {
  const s: SaveSuggestions = {
    source: null,
    rules: [
      suggested({ provider: 'ludusavi' }),
      suggested(),
      suggested({ rule: { path: '%DOCUMENTS%/My Games' }, resolvedPath: 'C:/Users/x/Documents/My Games' }),
    ],
  };
  const rows = suggestionRows(s);
  assert.deepEqual(rows.map((r) => r.provider), ['ludusavi', 'pcgamingwiki', 'pcgamingwiki']);
  assert.deepEqual(rows.map((r) => [r.selectable, r.defaultOn]), [[true, true], [true, true], [true, false]]);
  assert.match(rows[2]!.reason ?? '', /^Hint: %DOCUMENTS%\/My Games.*rules\.tooWide/);
});
