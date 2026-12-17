import assert from 'node:assert/strict';
import { test } from 'node:test';
import { deviceLabel } from '../../src/lib/device-label.ts';

test('a named device keeps its cleaned name', () => {
  assert.equal(deviceLabel('  Sam’s laptop\u202e ', 'ABCDEFGHIJ'), 'Sam’s laptop');
});

test('no name, a blank name or only control characters falls back to the id prefix', () => {
  for (const name of [null, undefined, '', '   ', '\u202e\u0007']) {
    assert.equal(deviceLabel(name, 'MOCK-FRIEND-AAAA'), 'Unnamed device · MOCK-FR');
  }
});

test('a short id is used whole, and the label is never empty', () => {
  assert.equal(deviceLabel('', 'p2p'), 'Unnamed device · p2p');
  assert.ok(deviceLabel('', '').length > 0);
});
