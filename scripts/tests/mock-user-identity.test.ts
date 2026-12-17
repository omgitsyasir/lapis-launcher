import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockUserIdentity, identityOptionsFromSearch } from '../../src/lib/adapter/mock-user-identity.ts';
import type { EngineEvent } from '../../src/lib/types.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);

function rig(initial: 'none' | 'ready' = 'none') {
  const events: EngineEvent[] = [];
  const made = createMockUserIdentity({ emit: (event) => void events.push(event), initial });
  return { ...made, events };
}

test('url: ready by default, none and a legacy store on request', () => {
  const base = { initial: 'ready', legacyStore: 'none' };
  assert.deepEqual(identityOptionsFromSearch(''), base);
  assert.deepEqual(identityOptionsFromSearch('?identity=none'), { ...base, initial: 'none' });
  assert.deepEqual(identityOptionsFromSearch('?legacy-store=1'), { ...base, legacyStore: 'ok' });
  assert.deepEqual(identityOptionsFromSearch('?legacy-store=fail'), { ...base, legacyStore: 'fail' });
});

test('create makes a ready identity and emits identityChanged', async () => {
  const { api, events } = rig();
  assert.equal((await api.userIdentity()).state, 'none');
  assert.equal((await api.createIdentity()).state, 'ready');
  assert.deepEqual(events.map((e) => e.type), ['identityChanged']);
  assert.equal((await api.userIdentity()).state, 'ready');
});

test('create when ready is identity.exists', async () => {
  const { api } = rig('ready');
  assert.equal(await code(api.createIdentity()), 'identity.exists');
});

test('profile and store ids need an identity and are kept', async () => {
  const { api, peek } = rig();
  assert.equal(await code(api.setProfileName('Sam')), 'identity.none');
  await api.createIdentity();
  await api.setProfileName('Sam');
  await api.setStoreId('steam', '42');
  await api.setStoreIdentity({ platform: 'steam', userId: '76561197960265770', accountId: '42' });
  assert.deepEqual(peek(), {
    profileName: 'Sam',
    storeIds: [{ namespace: 'steam', id: '42' }],
    storeIdentity: { platform: 'steam', userId: '76561197960265770', accountId: '42' },
  });
});

test('retry after a partial create: the remaining steps run on the ready identity, create stays identity.exists', async () => {
  const { api, peek } = rig();
  await api.createIdentity();
  // The wizard skips createIdentity when userIdentity() is ready and does only these.
  assert.equal((await api.userIdentity()).state, 'ready');
  assert.equal(await code(api.createIdentity()), 'identity.exists');
  await api.setProfileName('Sam');
  await api.setStoreId('steam', '42');
  await api.setStoreIdentity({ platform: 'steam', userId: '76561197960265770', accountId: '42' });
  assert.equal(peek().profileName, 'Sam');
  assert.equal(peek().storeIds.length, 1);
});

test('identityChanged carries only the state kind', async () => {
  const { api, events } = rig();
  await api.createIdentity();
  assert.deepEqual(events, [{ type: 'identityChanged', state: 'ready' }]);
});
