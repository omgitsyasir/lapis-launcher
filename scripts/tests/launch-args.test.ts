import assert from 'node:assert/strict';
import { test } from 'node:test';
import { formatArgs, parseArgs } from '../../src/lib/launch-args.ts';

test('splits on plain whitespace', () => {
  assert.deepEqual(parseArgs('-a -b  --c\td\ne'), ['-a', '-b', '--c', 'd', 'e']);
});

test('empty and blank input give no arguments', () => {
  assert.deepEqual(parseArgs(''), []);
  assert.deepEqual(parseArgs(' \t\n '), []);
});

test('double quotes group and are removed', () => {
  assert.deepEqual(parseArgs('"a b" c'), ['a b', 'c']);
});

test('adjacent text joins across quotes', () => {
  assert.deepEqual(parseArgs('--dir="C:\\My Games"'), ['--dir=C:\\My Games']);
  assert.deepEqual(parseArgs('a"b c"d'), ['ab cd']);
});

test('a backslash before a quote is a literal quote', () => {
  assert.deepEqual(parseArgs('\\"q\\"'), ['"q"']);
  assert.deepEqual(parseArgs('"say \\"hi\\""'), ['say "hi"']);
});

test('other backslashes stay as typed', () => {
  assert.deepEqual(parseArgs('C:\\Games\\x -p D:\\a\\b'), ['C:\\Games\\x', '-p', 'D:\\a\\b']);
});

test('an empty quoted pair is an empty argument', () => {
  assert.deepEqual(parseArgs('a "" b'), ['a', '', 'b']);
  assert.deepEqual(parseArgs('""'), ['']);
});

test('an unclosed quote runs to the end', () => {
  assert.deepEqual(parseArgs('a "b c'), ['a', 'b c']);
});

test('the plan example', () => {
  assert.deepEqual(
    parseArgs('-w "C:\\My Games\\x" --name="a b" \\"q\\" ""'),
    ['-w', 'C:\\My Games\\x', '--name=a b', '"q"', ''],
  );
});

test('formatArgs quotes only where needed', () => {
  assert.equal(formatArgs(['-a', 'b c', '', 'say "x"']), '-a "b c" "" "say \\"x\\""');
  assert.equal(formatArgs([]), '');
});

test('parseArgs(formatArgs(x)) round trips', () => {
  const samples = [
    [],
    ['-w', 'C:\\My Games\\x', '--name=a b', '"q"', ''],
    ['plain', 'with space', 'tab\there', 'quote"inside'],
    ['--dir=C:\\Games\\x'],
  ];
  for (const sample of samples) assert.deepEqual(parseArgs(formatArgs(sample)), sample);
});

test('round trips arguments ending in a backslash', () => {
  for (const list of [['C:\\My Dir\\'], ['C:\\My Dir\\\\'], ['a"b\\', 'x'], ['q\\"z y'], ['']]) {
    assert.deepEqual(parseArgs(formatArgs(list)), list);
  }
  assert.equal(formatArgs(['C:\\My Dir\\']), '"C:\\My Dir\\\\"');
});

test('plain backslash paths stay literal and unquoted', () => {
  assert.equal(formatArgs(['C:\\Games\\x\\']), 'C:\\Games\\x\\');
  assert.deepEqual(parseArgs('C:\\Games\\x\\ next'), ['C:\\Games\\x\\', 'next']);
  assert.deepEqual(parseArgs(formatArgs(['C:\\Games\\x\\'])), ['C:\\Games\\x\\']);
});
