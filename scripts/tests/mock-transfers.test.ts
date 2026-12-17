import assert from 'node:assert/strict';
import { test } from 'node:test';
import { mockTransfers, transferDestination } from '../../src/lib/mock/activity.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';

test('two Swarm jobs from the Steam Deck and one server download from Google Drive', () => {
  const jobs = mockTransfers();
  assert.deepEqual(jobs.map((j) => [j.kind, j.sourceLabel, j.driverKey]), [
    ['Swarm', 'Steam Deck', 'p2p'], ['Swarm', 'Steam Deck', 'p2p'], ['ServerDownload', 'Google Drive', 'remote:store'],
  ]);
  assert.deepEqual(jobs.map((j) => j.state), ['Running', 'Paused', 'Failed']);
});

test('nothing in the mock names a depot', () => {
  assert.ok(!/depot/i.test(JSON.stringify(mockTransfers())));
  const extensions = mockExtensions().extensions;
  assert.ok(!extensions.some((e) => /depot/i.test(`${e.id} ${e.displayName} ${e.provides.join()}`)));
});

test('the destination is the game folder under D:\\Games, without a patch suffix', () => {
  assert.equal(transferDestination('Rosewire Arena patch'), 'D:\\Games\\Rosewire Arena');
  assert.deepEqual(mockTransfers().map((j) => j.destination), [
    'D:\\Games\\Frostline Survey', 'D:\\Games\\Orchid Protocol', 'D:\\Games\\Rosewire Arena',
  ]);
});

test('after a dump replaces the title, the destination follows the loaded game', () => {
  // The same replacement mock/library.ts makes for a loaded game.
  const job = mockTransfers()[0]!;
  const loaded = job.title.replace('Frostline Survey', 'Portal 2');
  assert.equal(transferDestination(loaded), 'D:\\Games\\Portal 2');
});
