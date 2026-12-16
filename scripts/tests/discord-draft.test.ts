import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dirtyParts, draftFrom } from '../../src/lib/edit-logic.ts';
import type { GameEntity } from '../../src/lib/types.ts';

const entity = {
  id: 'g1', canonicalId: 'steam:1', title: 'Ember', state: 'Installed', stateDetail: null,
  metadata: {}, overlay: { layers: [] }, artwork: { images: [] }, actions: [], savePaths: [],
  playtime: { devices: {} }, capabilities: { canPlay: true, canUninstall: true },
} as unknown as GameEntity;

test('the Discord draft starts unloaded and never dirties while it is null', () => {
  const original = draftFrom(entity);
  assert.equal(original.discord, null);
  assert.deepEqual(dirtyParts(draftFrom(entity), original), []);
});

test('Customise, Reset, Customise stays clean whatever the key order', () => {
  const original = draftFrom(entity);
  original.discord = { timer: 'total', privacy: 'generic' };
  const draft = draftFrom(entity);
  draft.discord = { privacy: 'generic', timer: 'total', party: undefined };
  assert.deepEqual(dirtyParts(draft, original), []);
});

test('the Discord draft is dirty only when its overrides differ from the loaded ones', () => {
  const original = draftFrom(entity);
  original.discord = { privacy: 'gameOnly' };
  const draft = draftFrom(entity);
  draft.discord = { privacy: 'gameOnly' };
  assert.deepEqual(dirtyParts(draft, original), []);
  draft.discord = { privacy: 'generic' };
  assert.deepEqual(dirtyParts(draft, original), ['discord']);
  draft.discord = {};
  assert.deepEqual(dirtyParts(draft, original), ['discord']);
  draft.discord = null;
  assert.deepEqual(dirtyParts(draft, original), []);
});
