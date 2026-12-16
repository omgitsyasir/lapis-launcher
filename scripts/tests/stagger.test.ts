import assert from 'node:assert/strict';
import { test } from 'node:test';
import { STAGGER_CAP, entranceKey, staggerStep } from '../../src/lib/stagger.ts';

test('the first cards step in order', () => {
  assert.equal(staggerStep(0), 0);
  assert.equal(staggerStep(5), 5);
  assert.equal(staggerStep(STAGGER_CAP - 1), STAGGER_CAP - 1);
});

test('cards past the cap do not animate', () => {
  assert.equal(staggerStep(STAGGER_CAP), null);
  assert.equal(staggerStep(500), null);
});

test('bad indexes do not animate', () => {
  assert.equal(staggerStep(-1), null);
  assert.equal(staggerStep(1.5), null);
  assert.equal(staggerStep(Number.NaN), null);
});

test('view, filter and sort each change the key', () => {
  const base = { section: 'all', filter: 'any', sort: 'default' };
  const key = entranceKey(base);
  assert.notEqual(entranceKey({ ...base, section: 'recent' }), key);
  assert.notEqual(entranceKey({ ...base, filter: 'installed' }), key);
  assert.notEqual(entranceKey({ ...base, sort: 'title' }), key);
});

test('the same view gives the same key', () => {
  const parts = { section: 'all', filter: 'any', sort: 'default' };
  assert.equal(entranceKey(parts), entranceKey({ ...parts }));
});
