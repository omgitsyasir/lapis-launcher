import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ConflictLog } from '../../src/lib/conflict-log.ts';

test('a conflict seen twice is logged once, and again after it is resolved', () => {
  const log = new ConflictLog();
  assert.equal(log.first('g1'), true);
  assert.equal(log.first('g1'), false);
  assert.equal(log.first('g2'), true);
  log.resolved('g1');
  assert.equal(log.first('g1'), true);
});
