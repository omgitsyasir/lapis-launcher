import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockP9 } from '../../src/lib/adapter/mock-p9.ts';
import { BETA12_ONLY, gateBeta12, needsBeta12 } from '../../src/lib/core-gate.ts';

test('BETA12_ONLY names exactly the 17 beta.12 calls', () => {
  assert.deepEqual([...BETA12_ONLY].sort(), [
    'acceptFriend', 'acceptInvite', 'blockFriend', 'cancelInvite', 'createInvite', 'friends', 'invites',
    'friendSettings', 'migrateStoreId', 'planStoreIdMigration', 'removeFriend', 'setFriendNickname',
    'setFriendSettings', 'setStoreId', 'storeIdCollisions', 'storeIds', 'unblockFriend',
  ].sort());
  assert.equal(BETA12_ONLY.length, 17);
});

test('a gated method rejects lapis.needsCore with data.needs 0.1.0-beta.12 and calls nothing', async () => {
  let called = 0;
  const api = Object.fromEntries(BETA12_ONLY.map((name) => [name, async () => void (called += 1)]));
  const gated = gateBeta12(api);
  for (const name of BETA12_ONLY) {
    await assert.rejects(gated[name]!(), (error: { code: string; data: { needs: string } }) => {
      assert.equal(error.code, 'lapis.needsCore', name);
      assert.deepEqual(error.data, { needs: '0.1.0-beta.12' });
      return true;
    });
    assert.equal(gated[name], needsBeta12);
  }
  assert.equal(called, 0);
});

test('ungated methods pass through untouched', async () => {
  const api = { myDocuments: async () => 'mine', friends: async () => 'list', peek: 4 };
  const gated = gateBeta12(api);
  assert.equal(gated.myDocuments, api.myDocuments);
  assert.equal(gated.peek, 4);
  assert.notEqual(gated.friends, api.friends);
  // The original is not changed, and no method is added.
  assert.equal(await api.friends(), 'list');
  assert.deepEqual(Object.keys(gated), Object.keys(api));
});

const mockP9 = (search: string) =>
  createMockP9({
    emit: () => undefined,
    games: () => [],
    details: () => new Map(),
    steamIdentity: async () => ({ accountName: 'A', steamId64: '76561197960265729', language: 'english', generated: true }),
    search,
  }).api as unknown as Record<string, (...args: unknown[]) => Promise<unknown>>;

const refused = (api: Record<string, unknown>) => Object.keys(api).filter((name) => api[name] === needsBeta12).sort();

test('the mock with core=beta11 answers lapis.needsCore for exactly BETA12_ONLY', async () => {
  const api = mockP9('?core=beta11');
  assert.deepEqual(refused(api), [...BETA12_ONLY].sort());
  await assert.rejects(api.friends!(), { code: 'lapis.needsCore' });
  assert.equal(typeof (await api.userIdentity!()), 'object');
  assert.deepEqual(refused(mockP9('')), []);
});
