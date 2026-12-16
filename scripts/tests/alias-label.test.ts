import assert from 'node:assert/strict';
import { test } from 'node:test';
import { aliasLabels, aliasName } from '../../src/lib/alias-label.ts';

test('a merged record is named by its store, then by a device, never by its id', () => {
  assert.equal(aliasName('steam:620'), 'the Steam record');
  assert.equal(aliasName('alias-steam-deck', ['Desktop', 'Steam Deck']), 'the record from Steam Deck');
  assert.equal(aliasName('alias-9f3a'), 'the other record');
  assert.equal(aliasName('local:x', ['Desktop']), 'the other record');
});

test('two records that read the same keep a short id apart', () => {
  const labels = aliasLabels(['alias-aaaa1111', 'alias-bbbb2222']);
  assert.notEqual(labels['alias-aaaa1111'], labels['alias-bbbb2222']);
  assert.equal(aliasLabels(['steam:1', 'epic:2'])['epic:2'], 'the Epic record');
});
