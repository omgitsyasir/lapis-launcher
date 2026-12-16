import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  createKeptDrafts, discardAll, reconcile, saveAll, saveRefusal, withActionDefaults, type DraftPart,
} from '../../src/lib/tab-drafts-logic.ts';

function part(
  name: string, log: string[], dirty = true, ok = true, gameId = 'g1', blocked = false,
): DraftPart {
  return {
    gameId, dirty, blocked,
    save: async () => (log.push(`save ${name}`), ok),
    discard: () => void log.push(`discard ${name}`),
  };
}

test('saveAll saves the dirty parts in order and skips clean ones', async () => {
  const log: string[] = [];
  assert.equal(await saveAll([part('a', log), part('b', log, false), part('c', log)], 'g1'), true);
  assert.deepEqual(log, ['save a', 'save c']);
});

test('saveAll stops at the first refusal', async () => {
  const log: string[] = [];
  assert.equal(await saveAll([part('a', log), part('b', log, true, false), part('c', log)], 'g1'), false);
  assert.deepEqual(log, ['save a', 'save b']);
});

test('saveAll treats a throwing part as refused', async () => {
  const boom: DraftPart = { gameId: 'g1', dirty: true, blocked: false, save: async () => { throw new Error('x'); }, discard() {} };
  assert.equal(await saveAll([boom], 'g1'), false);
});

test('discardAll resets only the dirty parts', () => {
  const log: string[] = [];
  discardAll([part('a', log), part('b', log, false)]);
  assert.deepEqual(log, ['discard a']);
});

test('reconcile keeps edits on a re-read and restores a kept draft on the first read', () => {
  assert.deepEqual(reconcile({ sameGame: true, dirty: true, current: [1], stored: [2], kept: undefined }), [1]);
  assert.deepEqual(reconcile({ sameGame: true, dirty: false, current: [1], stored: [2], kept: undefined }), [2]);
  assert.deepEqual(reconcile({ sameGame: false, dirty: false, current: [], stored: [2], kept: [9] }), [9]);
  assert.deepEqual(reconcile({ sameGame: false, dirty: false, current: [], stored: [2], kept: undefined }), [2]);
});

test('kept drafts are per game and part, and taken once', () => {
  const kept = createKeptDrafts();
  kept.keep('g1', 'rules', [{ path: 'x' }]);
  assert.equal(kept.take('g2', 'rules'), undefined);
  assert.equal(kept.has('g1', 'actions'), false);
  assert.deepEqual(kept.take('g1', 'rules'), [{ path: 'x' }]);
  assert.equal(kept.take('g1', 'rules'), undefined);
});

test('saveAll refuses while a dirty part is blocked, and saves nothing', async () => {
  const log: string[] = [];
  const parts = [part('a', log), part('b', log, true, true, 'g1', true)];
  assert.equal(saveRefusal(parts, 'g1'), 'blocked');
  assert.equal(await saveAll(parts, 'g1'), false);
  assert.deepEqual(log, []);
});

test('a blocked part that is not dirty does not block', async () => {
  const log: string[] = [];
  assert.equal(await saveAll([part('a', log), part('b', log, false, true, 'g1', true)], 'g1'), true);
  assert.deepEqual(log, ['save a']);
});

test('saveAll refuses a part read for another game, and saves nothing', async () => {
  const log: string[] = [];
  const parts = [part('a', log), part('b', log, true, true, 'g2')];
  assert.equal(saveRefusal(parts, 'g1'), 'otherGame');
  assert.equal(await saveAll(parts, 'g1'), false);
  assert.deepEqual(log, []);
  assert.equal(saveRefusal([part('c', log, false, true, 'g2')], 'g1'), null);
});

test('withActionDefaults gives an action without a kind the editor default, and keeps a set one', () => {
  const [bare, tool] = withActionDefaults([
    { name: 'Play', isPrimary: true, executable: 'a.exe' },
    { name: 'Edit', isPrimary: false, kind: 'editor' },
  ]);
  assert.equal(bare?.kind, 'game');
  assert.equal(tool?.kind, 'editor');
  assert.deepEqual(withActionDefaults(withActionDefaults([{ name: 'x', isPrimary: true }])), [
    { name: 'x', isPrimary: true, kind: 'game' },
  ]);
});
