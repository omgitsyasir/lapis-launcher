import assert from 'node:assert/strict';
import { test } from 'node:test';
import { suggestionRows } from '../../src/lib/auto-detect.ts';
import type { SaveSuggestions } from '../../src/lib/compat-types.ts';
import type { SavePathRule } from '../../src/lib/edit-types.ts';
import {
  firstWidePath, refusalRow, ruleProblem, savePathProblem, savePathRefusal,
} from '../../src/lib/save-rule-logic.ts';
import { tooWideRule } from '../../src/lib/wide-rule.ts';

const rule = (path: string, include: string[] = [], workingDir: string | null = null): SavePathRule => ({
  path, kind: 'File', os: ['windows'], workingDir, isRegex: false, include, recursive: true, store: null,
});
const wide = (path: string, include: string[] = [], workingDir: string | null = null) =>
  tooWideRule({ path, include, workingDir });

test('wide: anchors are judged by the folder they stand for', () => {
  for (const path of ['%APPDATA%', '%DOCUMENTS%/My Games', '%PROGRAMDATA%', '%PUBLIC%/Documents',
    '$XDG_CONFIG_HOME', '${XDG_STATE_HOME}', '~/.cache', '~', '%USERPROFILE%/Documents/My Games',
    '%documents%/my games/', '$XDG_RUNTIME_HOME']) {
    assert.equal(wide(path), true, path);
  }
  for (const path of ['%APPDATA%/Game', '$XDG_CONFIG_HOME/game', '%DOCUMENTS%/My Games/Foo',
    '%PROGRAMDATA%/Foo', '%PUBLIC%/Documents/Steam/CODEX', '$XDG_DATA_HOME/foo', 'saves', '{InstallDir}/save']) {
    assert.equal(wide(path), false, path);
  }
  assert.equal(wide('%APPDATA%', ['*.sav']), true);
});

test('wide: short names, OneDrive, install folder and working dir', () => {
  assert.equal(wide('%USERPROFILE%/DOCUME~1'), true);
  assert.equal(wide('%APPDATA%/Game~'), false);
  assert.equal(wide('%USERPROFILE%/OneDrive/Documents'), true);
  assert.equal(wide('%USERPROFILE%/OneDrive - Contoso/Pictures'), true);
  assert.equal(wide('%USERPROFILE%/OneDrive/Documents/Game'), false);
  assert.equal(wide('OneDrive'), false);
  assert.equal(wide('{InstallDir}'), true);
  assert.equal(wide('{InstallDir}', ['*.sav']), false);
  assert.equal(wide('.', ['*.sav']), false);
  assert.equal(wide('.', [], '%APPDATA%'), true);
  assert.equal(wide('Game', [], '%APPDATA%'), false);
  assert.equal(wide('Roaming', [], '%USERPROFILE%/AppData'), true);
  assert.equal(wide('%APPDATA%', [], 'saves'), true);
  assert.equal(wide('.', ['*'], '%APPDATA%'), true);
});

test('savePathProblem: check_save_paths first, then the first too-wide rule', () => {
  assert.equal(savePathProblem([rule('%APPDATA%/Game')]), null);
  assert.equal(savePathProblem([rule('  ')])?.code, 'library.invalidSavePath');
  assert.equal(savePathProblem([rule('{InstallDir}/../x')])?.code, 'library.invalidSavePath');
  assert.equal(savePathProblem([{ ...rule('a'), store: 'bad store' }])?.code, 'library.invalidSavePath');
  assert.equal(savePathProblem([rule('a', ['b/c'])])?.code, 'library.invalidSavePath');
  assert.equal(savePathProblem([rule('a', [''])])?.code, 'library.invalidSavePath');
  assert.equal(savePathProblem([rule('a', ['{Store}'])])?.code, 'library.invalidSavePath');
  const mixed = savePathProblem([rule('%APPDATA%'), rule('')]);
  assert.equal(mixed?.code, 'library.invalidSavePath');
  const only = savePathProblem([rule('%APPDATA%'), rule('%DOCUMENTS%/My Games')]);
  assert.equal(only?.code, 'rules.tooWide');
  assert.equal(only?.message, '%APPDATA% takes in too much of the disk');
  assert.equal(ruleProblem(rule('%APPDATA%'))?.code, 'rules.tooWide');
  assert.equal(ruleProblem(rule('%APPDATA%/G')), null);
});

const suggestion = (path: string): SaveSuggestions => ({
  source: null,
  rules: [{
    kind: 'save', os: 'windows', template: path,
    rule: { path, kind: 'File', os: ['windows'] }, resolvedPath: path, exists: true, skipped: null,
  }],
});

test('suggestionRows: a too-wide suggestion starts unticked with a hint, core decides; provider defaults', () => {
  const [row] = suggestionRows(suggestion('%APPDATA%'));
  assert.equal(row.selectable, true);
  assert.equal(row.defaultOn, false);
  assert.match(row.reason ?? '', /^Hint: %APPDATA% looks too wide.*rules\.tooWide/);
  assert.equal(row.provider, 'pcgamingwiki');
  const [fine] = suggestionRows(suggestion('%APPDATA%/Game'));
  assert.deepEqual([fine.selectable, fine.defaultOn, fine.reason], [true, true, null]);
});

test('savePathRefusal is what the mock answers: core codes, core wording for too wide', () => {
  assert.equal(savePathRefusal([rule('%APPDATA%/G')]), null);
  assert.deepEqual(savePathRefusal([rule('%DOCUMENTS%/My Games')]), {
    code: 'rules.tooWide', message: "'%DOCUMENTS%/My Games' takes in far more than one game's files",
  });
  assert.equal(savePathRefusal([rule('%APPDATA%'), rule('')])?.code, 'library.invalidSavePath');
  assert.equal(savePathRefusal([rule('')])?.message, 'Every rule needs a path.');
});

test('refusalRow: core\'s refusal follows its row only while that row keeps the refused path', () => {
  const rules = [rule('%APPDATA%/G'), rule('%APPDATA%'), rule('%DOCUMENTS%/My Games')];
  assert.equal(firstWidePath(rules), '%APPDATA%');
  assert.equal(refusalRow(rules, '%APPDATA%'), 1);
  // The row's path changed: it no longer shows core's message for the old path.
  rules[1] = rule('%APPDATA%/Other');
  assert.equal(refusalRow(rules, '%APPDATA%'), -1);
  // Another row is still too wide, but core refused a different path.
  assert.equal(firstWidePath(rules), '%DOCUMENTS%/My Games');
  assert.equal(refusalRow(rules, '%DOCUMENTS%/My Games'), 2);
  assert.equal(refusalRow([], '%APPDATA%'), -1);
  assert.equal(refusalRow(rules, null), -1);
  assert.equal(firstWidePath([rule('%APPDATA%/G')]), null);
});
