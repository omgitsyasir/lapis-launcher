import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockUserIdentity, identityOptionsFromSearch } from '../../src/lib/adapter/mock-user-identity.ts';
import { gateBeta12 } from '../../src/lib/core-gate.ts';
import { isSettling, pendingJoin, rememberJoin, resumeJoin, type JoinStorage } from '../../src/lib/join-resume.ts';
import { FIXTURE_KIT_TEXT, FIXTURE_PASSPHRASE } from '../../src/lib/mock/identity-fixtures.ts';
import { claimStoreId } from '../../src/lib/store-id-change.ts';
import { accountIdFromUserId, steamId64FromAccountId } from '../../src/lib/store-id.ts';
import type { EngineEvent } from '../../src/lib/types.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);
const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function rig(initial: 'none' | 'ready' = 'none', joinExpires = false) {
  const events: EngineEvent[] = [];
  const made = createMockUserIdentity({
    emit: (event) => void events.push(event), initial, joinExpires, approveMs: 20, stepMs: 10, expireMs: 100,
  });
  return { ...made, events };
}

test('url: ready by default, none and expire on request', () => {
  const base = { initial: 'ready', joinExpires: false, incoming: false, incomingExpires: false, legacyStore: 'none' };
  assert.deepEqual(identityOptionsFromSearch(''), base);
  assert.deepEqual(identityOptionsFromSearch('?identity=none&join=expire'), { ...base, initial: 'none', joinExpires: true });
  assert.deepEqual(identityOptionsFromSearch('?join=incoming'), { ...base, incoming: true });
  assert.deepEqual(identityOptionsFromSearch('?join=incoming-expire'), { ...base, incoming: true, incomingExpires: true });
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

test('create, join and restore when ready are identity.exists', async () => {
  const { api } = rig('ready');
  assert.equal(await code(api.createIdentity()), 'identity.exists');
  assert.equal(await code(api.beginJoin()), 'identity.exists');
  assert.equal(await code(api.restoreIdentity(FIXTURE_KIT_TEXT, FIXTURE_PASSPHRASE)), 'identity.exists');
});

test('restore: the kit in any case with spaces, and a bad kit or passphrase', async () => {
  const messy = FIXTURE_KIT_TEXT.toLowerCase().replaceAll('-', ' ');
  const good = rig();
  assert.equal((await good.api.restoreIdentity(messy, FIXTURE_PASSPHRASE)).state, 'ready');
  const bad = rig();
  assert.equal(await code(bad.api.restoreIdentity(messy, 'wrong')), 'identity.badKit');
  assert.equal(await code(bad.api.restoreIdentity('nonsense', FIXTURE_PASSPHRASE)), 'identity.badKit');
});

test('export: a passphrase under 12 characters is weak', async () => {
  const { api } = rig('ready');
  assert.equal(await code(api.exportRecoveryKit('short')), 'identity.weakPassphrase');
  assert.equal((await api.exportRecoveryKit('twelve chars!')).text, FIXTURE_KIT_TEXT);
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

test('kit text: Base32 groups of 4 with a checksum group, no word prefix', () => {
  assert.match(FIXTURE_KIT_TEXT, /^([A-Z2-7]{4}-)+[A-Z2-7]{4}$/);
});

test('join: a request for 15 minutes, approved, then the datasets arrive one by one', async () => {
  const { api, events } = rig();
  const request = await api.beginJoin();
  assert.match(request.code, /^[A-Z2-7]{5}-[A-Z2-7]{5}$/);
  assert.equal(request.expiresAtMs - request.createdAtMs, 15 * 60_000);
  assert.equal((await api.completeJoin(request.requestId)).state, 'none');
  await wait(120);
  assert.deepEqual(events.map((e) => e.type === 'initialSyncComplete' ? e.dataset : e.type), [
    'identityChanged', 'identity', 'library', 'saves', 'friends',
  ]);
  assert.equal((await api.completeJoin(request.requestId)).state, 'ready');
  assert.ok((await api.initialSyncStatus()).every((row) => row.done));
});

test('join: cancel stops the approval', async () => {
  const { api, events } = rig();
  const request = await api.beginJoin();
  await api.cancelJoin(request.requestId);
  await wait(60);
  assert.equal(events.length, 0);
  assert.equal(await code(api.completeJoin(request.requestId)), 'join.stale');
});

test('join=expire: never approved, completeJoin says joinExpired', async () => {
  const { api, events } = rig('none', true);
  const request = await api.beginJoin();
  assert.ok(request.expiresAtMs - request.createdAtMs < 15 * 60_000);
  await wait(60);
  assert.equal(events.length, 0);
  await wait(request.expiresAtMs - Date.now() + 20);
  assert.equal(await code(api.completeJoin(request.requestId)), 'identity.joinExpired');
});

test('identityChanged carries only the state kind', async () => {
  const { api, events } = rig();
  await api.createIdentity();
  assert.deepEqual(events, [{ type: 'identityChanged', state: 'ready' }]);
});

// `?core=beta11`: the same mock with the beta.12 calls refused.
function beta11(joinExpires = false) {
  const made = rig('none', joinExpires);
  const values = new Map<string, string>();
  const storage: JoinStorage = {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
    removeItem: (key) => void values.delete(key),
  };
  return { ...made, api: gateBeta12(made.api), storage };
}

test("core=beta11: I'm new finishes with the store id skipped and no error", async () => {
  const { api, peek } = beta11();
  const made = await api.createIdentity();
  assert.ok(made.state === 'ready');
  await api.setProfileName('Sam');
  const steam = { accountName: 'Sam', steamId64: steamId64FromAccountId(7), language: 'english', generated: true };
  await claimStoreId({ ...api, getIdentity: async () => steam }, made.userId);
  const accountId = accountIdFromUserId(made.userId);
  assert.deepEqual(peek(), {
    profileName: 'Sam',
    storeIds: [],
    storeIdentity: { platform: 'steam', userId: steamId64FromAccountId(accountId), accountId: String(accountId) },
  });
});

test('core=beta11: a restart during a join completes when the grant arrived', async () => {
  const { api, storage } = beta11();
  rememberJoin(storage, await api.beginJoin());
  await wait(40);
  const resumed = await resumeJoin(api, storage, Date.now());
  assert.ok(resumed.kind === 'ready' && resumed.state.state === 'ready');
  assert.equal(pendingJoin(storage), null);
  assert.ok(isSettling(storage, resumed.state.userId));
});

test('core=beta11: a restart after expiry asks for a new code', async () => {
  const { api, storage } = beta11(true);
  const request = await api.beginJoin();
  rememberJoin(storage, request);
  await wait(request.expiresAtMs - Date.now() + 20);
  assert.deepEqual(await resumeJoin(api, storage, Date.now()), { kind: 'lost' });
  assert.equal(pendingJoin(storage), null);
  assert.notEqual((await api.beginJoin()).requestId, undefined);
});
