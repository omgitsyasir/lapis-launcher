import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isPrivate, privateChange } from '../../src/lib/run-privacy.ts';

test('only private "true" makes a run private', () => {
  assert.equal(isPrivate({ private: 'true' }), true);
  assert.equal(isPrivate({ private: 'false' }), false);
  assert.equal(isPrivate({}), false);
});

test('off removes the attribute and never sends "false"', () => {
  assert.deepEqual(privateChange(true), { private: 'true' });
  assert.deepEqual(privateChange(false), { private: null });
});
