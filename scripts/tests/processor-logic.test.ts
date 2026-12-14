import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  checkName, checkOutputPattern, checkPath, checkProcessorExe, checkTimeout, checkToolId,
  checkToolList, checkArgs, checkTool, exeOptions, newToolDraft, PLACEHOLDER_HELP, processorView, splitToolArgs, suggestToolId,
} from '../../src/lib/processor-logic.ts';
import {
  globMatches, outputPatternHint, patternMatches, simulatedOutcome,
} from '../../src/lib/processor-sim.ts';
import type { GameProcessor } from '../../src/lib/processor-types.ts';

const tool = (id: string) => ({ ...newToolDraft(), id, name: id, path: 'C:\\t.exe' });
const tokens = (text: string) => {
  const result = splitToolArgs(text);
  assert.equal(result.ok, true, text);
  return result.ok ? result.tokens : [];
};

test('tool ids', () => {
  for (const ok of ['a', 'a.b-c_9', '0', 'a'.repeat(64)]) assert.equal(checkToolId(ok), null, ok);
  for (const bad of ['', '-a', 'a.', 'A', 'a'.repeat(65), 'a b', '_a', 'a_']) {
    assert.match(checkToolId(bad) ?? '', /A tool id is 1 to 64/, bad);
  }
});

test('names, paths and timeouts', () => {
  assert.equal(checkName('x'), null);
  assert.equal(checkName(`  ${'x'.repeat(100)}  `), null);
  assert.notEqual(checkName('   '), null);
  assert.notEqual(checkName(''), null);
  assert.notEqual(checkName('x'.repeat(101)), null);
  for (const ok of ['C:\\t.exe', 'C:/t.exe', '\\\\srv\\share\\t.exe', '/usr/bin/t']) assert.equal(checkPath(ok), null, ok);
  for (const bad of ['', '  ', 'tool.exe', 'tools\\t.exe', './t']) assert.notEqual(checkPath(bad), null, bad);
  for (const ok of [1, 60, 600]) assert.equal(checkTimeout(ok), null);
  for (const bad of [0, 601, 1.5, Number.NaN]) assert.notEqual(checkTimeout(bad), null);
});

test('argument splitting', () => {
  assert.deepEqual(tokens('a b  c'), ['a', 'b', 'c']);
  assert.deepEqual(tokens('"a b" c'), ['a b', 'c']);
  assert.deepEqual(tokens("'a \"b\"' c"), ['a "b"', 'c']);
  assert.deepEqual(tokens('"a \\"b\\" \\\\ \\n"'), ['a "b" \\ \\n']);
  assert.deepEqual(tokens('"" x'), ['', 'x']);
  assert.deepEqual(tokens('C:\\dir\\file.exe'), ['C:\\dir\\file.exe']);
  assert.deepEqual(tokens('--out="{output}"'), ['--out={output}']);
  assert.deepEqual(tokens(''), []);
  assert.equal(splitToolArgs('"open').ok, false);
  assert.equal(splitToolArgs("'open").ok, false);
  assert.equal(splitToolArgs(Array(65).fill('a').join(' ')).ok, false);
  assert.equal(splitToolArgs(Array(64).fill('a').join(' ')).ok, true);
  assert.equal(splitToolArgs('a'.repeat(4097)).ok, false);
  assert.equal(splitToolArgs('é'.repeat(2049)).ok, false);
  assert.equal(splitToolArgs('a'.repeat(4096)).ok, true);
});

test('argument placeholders', () => {
  assert.equal(checkArgs('"{input}" "{output}" {dir} {exeName}'), null);
  assert.equal(checkArgs('{{input}}'), null);
  assert.equal(checkArgs('"{{" "}}"'), null);
  assert.equal(checkArgs('{nope}'), "unknown placeholder '{nope}'");
  assert.notEqual(checkArgs('{input'), null);
  assert.notEqual(checkArgs('input}'), null);
  assert.notEqual(checkArgs('"unterminated'), null);
});

test('output patterns', () => {
  for (const ok of ['{exeName}', 'out/{exeName}', '{{x}}']) assert.equal(checkOutputPattern(ok), null, ok);
  for (const bad of ['', '../x', '/x', 'C:x', 'a//b', '{input}', 'x'.repeat(257), 'a\\b', './a', 'a/', '{exeName']) {
    assert.notEqual(checkOutputPattern(bad), null, bad);
  }
  assert.equal(checkOutputPattern('x'.repeat(256)), null);
});

test('tool lists', () => {
  assert.equal(checkToolList([tool('a'), tool('b')]), null);
  assert.equal(checkToolList([tool('a'), tool('a')]), "the tool id 'a' is used twice");
  assert.notEqual(checkToolList([tool('a'), { ...tool('a'), id: 'A' }]), null);
  const many = Array.from({ length: 33 }, (_, i) => tool(`t${i}`));
  assert.notEqual(checkToolList(many), null);
  assert.equal(checkToolList(many.slice(0, 32)), null);
  assert.equal(checkToolList([{ ...tool('a'), path: 'rel.exe' }]), checkPath('rel.exe'));
  // The engine's order: id, name, path, args, pattern, timeout.
  assert.equal(checkToolList([{ ...tool('A'), name: '' }]), checkToolId('A'));
});

test('processor exe', () => {
  assert.equal(checkProcessorExe(null), null);
  assert.equal(checkProcessorExe('bin/Game.exe'), null);
  assert.equal(checkProcessorExe('bin\\Game.exe'), null);
  for (const bad of ['', '  ', '/bin/g.exe', '\\g.exe', 'C:g.exe', 'a/../g.exe', '..\\g.exe', 'a\0b']) {
    assert.notEqual(checkProcessorExe(bad), null, bad);
  }
});

test('suggested ids', () => {
  assert.equal(suggestToolId('My Tool!'), 'my-tool');
  assert.equal(suggestToolId('  --Hello World--  '), 'hello-world');
  assert.equal(suggestToolId('a.b_c'), 'a.b_c');
  assert.equal(suggestToolId('!!!'), '');
  const long = suggestToolId(`${'a'.repeat(63)} b`);
  assert.equal(long, 'a'.repeat(63));
  assert.equal(checkToolId(suggestToolId('Unpacker (v2)')), null);
});

test('processor view', () => {
  const p = (status: GameProcessor['status'], message?: string): GameProcessor => ({
    enabled: true, toolId: 't', exe: null, status,
    record: message === undefined ? null : { status: 'failed', sourceSha256: '', toolId: 't', ranAt: '', message },
  });
  assert.deepEqual(processorView(null, false), { label: 'Off', tone: 'neutral', message: null });
  assert.equal(processorView(p('off'), false).label, 'Off');
  assert.deepEqual(processorView(p('pending'), false), { label: 'Pending', tone: 'warn', message: null });
  assert.deepEqual(processorView(p('applied'), false), { label: 'Applied', tone: 'installed', message: null });
  assert.deepEqual(processorView(p('notNeeded'), false), { label: 'Not needed', tone: 'neutral', message: null });
  assert.deepEqual(processorView(p('failed', 'boom'), false), { label: 'Failed', tone: 'error', message: 'boom' });
  assert.equal(processorView(p('failed'), false).message, 'The tool failed.');
  assert.deepEqual(processorView(p('applied'), true), { label: 'Running', tone: 'running', message: null });
  assert.equal(processorView(null, true).label, 'Running');
});

test('exe options', () => {
  assert.deepEqual(exeOptions(null, []), [{ value: null, label: 'Primary executable' }]);
  const options = exeOptions('bin\\Game.exe', [
    { path: 'bin/game.exe' }, { path: 'tools/a.exe' }, { path: 'TOOLS/A.exe' },
  ]);
  assert.deepEqual(options, [
    { value: null, label: 'Primary executable (bin\\Game.exe)' },
    { value: 'tools/a.exe', label: 'tools/a.exe' },
  ]);
});

test('the default tool writes to out/{exeName} and passes the checks', () => {
  const draft = newToolDraft();
  assert.equal(draft.outputPattern, 'out/{exeName}');
  assert.equal(draft.args, '"{input}" "{output}"');
  assert.equal(checkOutputPattern(draft.outputPattern), null);
  assert.equal(checkTool({ ...draft, id: 'a', name: 'A', path: 'C:\\t.exe' }), null);
});

test('placeholder help matches the engine', () => {
  const meaning = (token: string) => PLACEHOLDER_HELP.find((item) => item.token === token)?.meaning ?? '';
  assert.match(meaning('{output}'), /out\//);
  assert.match(meaning('{dir}'), /work folder/);
  assert.match(meaning('{input}'), /copy/);
});

test('globMatches and patternMatches', () => {
  assert.equal(globMatches('*.exe', 'Game.EXE'), true);
  assert.equal(globMatches('?ame.exe', 'game.exe'), true);
  assert.equal(globMatches('?ame.exe', 'ame.exe'), false);
  assert.equal(patternMatches('out/{exeName}', 'game.exe', 'out/game.exe'), true);
  assert.equal(patternMatches('{exeName}', 'game.exe', 'out/game.exe'), false);
  assert.equal(patternMatches('out/*', 'game.exe', 'game.exe'), false);
});

test('simulatedOutcome and outputPatternHint', () => {
  const base = tool('t');
  assert.equal(simulatedOutcome(base, 'game.exe'), 'applied');
  assert.equal(outputPatternHint(base), null);
  const flat = { ...base, outputPattern: '{exeName}' };
  assert.equal(simulatedOutcome(flat, 'game.exe'), 'notNeeded');
  assert.notEqual(outputPatternHint(flat), null);
  assert.equal(simulatedOutcome({ ...flat, args: '' }, 'game.exe'), 'applied');
});
