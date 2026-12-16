import assert from 'node:assert/strict';
import { test } from 'node:test';
import { problemsByField } from '../../src/lib/config-problems.ts';
import {
  buildValue, checkAll, checkField, fieldsOf, fromInput, initialDraft, secretPointer, secretState,
} from '../../src/lib/config-schema.ts';
import type { ConfigSchema } from '../../src/lib/extension-types.ts';

const schema: ConfigSchema = {
  type: 'object',
  required: ['port'],
  properties: {
    key: { type: 'string', format: 'secret', pattern: '^[0-9a-f]{4}$' },
    language: { type: 'string', enum: ['en', 'de'], default: 'en', title: 'Language' },
    adult: { type: 'boolean', default: false },
    port: { type: 'integer', minimum: 1, maximum: 50, default: 20 },
    ratio: { type: 'number' },
    name: { type: 'string', minLength: 2, maxLength: 5, pattern: '^[a-z]+$', description: 'A name.' },
    tags: { type: 'array', items: { type: 'string' } },
    nested: { type: 'object' },
  },
};

const fields = fieldsOf(schema);
const field = (key: string) => {
  const found = fields.find((item) => item.key === key);
  assert.ok(found, key);
  return found;
};

test('every property gets the control its schema asks for, in declaration order', () => {
  assert.deepEqual(fields.map((item) => [item.key, item.kind]), [
    ['key', 'secret'], ['language', 'select'], ['adult', 'toggle'], ['port', 'number'],
    ['ratio', 'number'], ['name', 'text'], ['tags', 'unsupported'], ['nested', 'unsupported'],
  ]);
  assert.equal(field('language').title, 'Language');
  assert.equal(field('adult').title, 'adult');
  assert.equal(field('name').description, 'A name.');
  assert.equal(field('port').required, true);
  assert.deepEqual([field('port').min, field('port').max, field('port').integer], [1, 50, true]);
  assert.equal(field('ratio').integer, false);
  assert.deepEqual(field('language').options, ['en', 'de']);
  assert.deepEqual(fieldsOf(null), []);
});

test('input becomes a typed value; empty optionals are undefined', () => {
  assert.equal(fromInput(field('port'), '12'), 12);
  assert.equal(fromInput(field('port'), ' '), undefined);
  assert.equal(fromInput(field('port'), 'abc'), 'abc');
  assert.equal(fromInput(field('ratio'), '1.5'), 1.5);
  assert.equal(fromInput(field('adult'), true), true);
  assert.equal(fromInput(field('adult'), false), false);
  assert.equal(fromInput(field('language'), 'de'), 'de');
  assert.equal(fromInput(field('language'), ''), undefined);
  assert.equal(fromInput(field('name'), ''), undefined);
  assert.equal(fromInput(field('name'), 'abc'), 'abc');
});

test('checks use the engine words', () => {
  assert.equal(checkField(field('port'), 99), 'must be at most 50');
  assert.equal(checkField(field('port'), 0), 'must be at least 1');
  assert.equal(checkField(field('port'), 1.5), 'must be an integer');
  assert.equal(checkField(field('port'), 'abc'), 'must be an integer');
  assert.equal(checkField(field('port'), undefined), 'is required');
  assert.equal(checkField(field('port'), 7), null);
  assert.equal(checkField(field('ratio'), 'x'), 'must be a number');
  assert.equal(checkField(field('ratio'), undefined), null);
  assert.equal(checkField(field('language'), 'fr'), 'must be one of the listed values');
  assert.equal(checkField(field('name'), 'a'), 'must have at least 2 characters');
  assert.equal(checkField(field('name'), 'abcdef'), 'must have at most 5 characters');
  assert.equal(checkField(field('name'), 'AB'), 'must match the pattern');
  assert.equal(checkField(field('name'), 'ab'), null);
  assert.equal(checkField(field('key'), 'zzzz'), 'must match the pattern');
  assert.equal(checkField(field('key'), 'ab12'), null);
  assert.equal(checkField(field('tags'), 'anything'), null);
  assert.deepEqual(checkAll(fields, { port: 99, name: 'ab' }), { port: 'must be at most 50' });
});

test('a pattern JavaScript cannot compile is left to the engine', () => {
  const rust = fieldsOf({ type: 'object', properties: { id: { type: 'string', pattern: '(?<=a)b(' } } });
  assert.equal(checkField(rust[0]!, 'whatever'), null);
});

test('the form starts from the effective config and never shows a secret', () => {
  const draft = initialDraft(fields, { key: 'ab12', language: 'de', port: 5, tags: ['a'] });
  assert.deepEqual(draft, { language: 'de', adult: false, port: 5 });
  assert.deepEqual(initialDraft(fields, {}), { language: 'en', adult: false, port: 20 });
});

test('the value sent drops empty secrets and optionals and keeps what the form cannot edit', () => {
  const draft = { key: '', language: 'de', adult: false, port: 5, ratio: undefined, name: '' };
  const current = { tags: ['a', 'b'], nested: { x: 1 }, language: 'en' };
  assert.deepEqual(buildValue(fields, draft, current), {
    language: 'de', adult: false, port: 5, tags: ['a', 'b'], nested: { x: 1 },
  });
  assert.equal('key' in buildValue(fields, draft), false);
});

test('a secret is sent only when edited: set as a string, clear as null, otherwise absent', () => {
  const draft = { key: 'typed-into-the-draft', language: 'de', adult: false, port: 5 };
  const sent = (edits: Parameters<typeof buildValue>[3], current = {}) => buildValue(fields, draft, current, edits);
  assert.equal('key' in sent({}), false);
  assert.equal('key' in sent({ key: { kind: 'set', value: '' } }), false);
  assert.equal(sent({ key: { kind: 'set', value: 'ab12' } }).key, 'ab12');
  assert.equal(sent({ key: { kind: 'clear' } }).key, null);
  assert.equal('key' in sent({ key: { kind: 'clear' } }), true);
  // A secret in `current` never rides along, and other fields are unaffected by an edit.
  const leaked = sent({}, { key: 'ab12' });
  assert.equal('key' in leaked, false);
  assert.deepEqual(sent({ key: { kind: 'clear' } }), { key: null, language: 'de', adult: false, port: 5 });
});

test('secret pointers escape like RFC 6901; the state comes from secretsSet', () => {
  assert.equal(secretPointer('webApiKey'), '/webApiKey');
  assert.equal(secretPointer('a/b~c'), '/a~1b~0c');
  const key = field('key');
  assert.equal(secretState(key, { secretsSet: ['/key'] }), 'set');
  assert.equal(secretState(key, { secretsSet: ['/other'] }), 'notSet');
  assert.equal(secretState(key, { secretsSet: [] }), 'notSet');
});

test('a secret is checked only when a value is set; a clear or untouched one is valid', () => {
  const required = fieldsOf({ properties: { key: { type: 'string', format: 'secret', pattern: '^[0-9a-f]{4}$' } }, required: ['key'] });
  assert.deepEqual(checkAll(required, {}), {});
  assert.deepEqual(checkAll(required, {}, { key: { kind: 'clear' } }), {});
  assert.deepEqual(checkAll(required, {}, { key: { kind: 'set', value: 'ab12' } }), {});
  assert.deepEqual(checkAll(required, {}, { key: { kind: 'set', value: 'nope' } }), { key: 'must match the pattern' });
  assert.equal(checkField(required[0], undefined), null);
});

test('engine problems are split by field', () => {
  const message = "invalid config for extension 'lapis-meta-steam': /maxResults: must be at most 50; /webApiKey: must match the pattern";
  assert.deepEqual(problemsByField(message), {
    fields: { maxResults: 'must be at most 50', webApiKey: 'must match the pattern' },
    other: [],
  });
});

test('problems without a field, nested pointers, escapes and the count of more go to the right place', () => {
  const message = "invalid config for extension 'x': /: must be an object; /a~1b: is required; /list/2: must be a string; /list/3: must be a string; and 4 more";
  assert.deepEqual(problemsByField(message), {
    fields: { 'a/b': 'is required', list: '2: must be a string; 3: must be a string' },
    other: ['must be an object', 'and 4 more'],
  });
  assert.deepEqual(problemsByField('something else'), { fields: {}, other: ['something else'] });
  assert.deepEqual(problemsByField("invalid config for extension 'x': /~0t: bad"), {
    fields: { '~t': 'bad' }, other: [],
  });
});
