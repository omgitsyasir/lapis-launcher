// The live identity adapter against a stubbed Tauri `invoke`: no app and no engine.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { tauriUserIdentity as api } from '../../src/lib/adapter/tauri-user-identity.ts';
import { welcomeGate } from '../../src/lib/welcome-gate.ts';

const calls: [string, unknown][] = [];
const answers = new Map<string, unknown>();
Object.assign(globalThis, {
  window: {
    __TAURI_INTERNALS__: {
      invoke: async (command: string, args: unknown) => {
        calls.push([command, args]);
        return structuredClone(answers.get(command));
      },
    },
  },
});

beforeEach(() => {
  calls.length = 0;
  answers.clear();
});

const ready = {
  state: 'ready', userId: 'u', fingerprint: 'U', createdAt: 't', deviceId: 'd',
  devices: [{ deviceId: 'd', name: 'PC', os: 'Windows', isThisDevice: true, lastSeenAt: null, lastSyncAt: null, via: [] }],
};

test('each identity call invokes its command with camelCase args', async () => {
  for (const command of ['user_identity', 'create_identity']) answers.set(command, ready);
  await api.userIdentity();
  await api.createIdentity();
  const input = { platform: 'steam', userId: '76561197960265770', accountId: '42' };
  await api.setStoreIdentity(input);
  assert.deepEqual(calls, [
    ['user_identity', {}],
    ['create_identity', {}],
    ['set_store_identity', { input }],
  ]);
});

test('an existing ready identity from beta.11 opens as ready, with no wizard and no other call', async () => {
  const stored = new Map([['lapis.pendingJoin', '{"requestId":"r","expiresAtMs":1}']]);
  Object.assign(globalThis, { localStorage: { getItem: (key: string) => stored.get(key) ?? null } });
  answers.set('user_identity', ready);
  const state = await api.userIdentity();
  assert.equal(state.state, 'ready');
  const at = { unavailable: false, state, status: 'pending', libraryLoaded: true, games: 0 } as const;
  assert.equal(welcomeGate(at), 'none');
  assert.equal(welcomeGate({ ...at, state: { state: 'none' } }), 'wizard');
  assert.equal(welcomeGate({ ...at, state: { state: 'none' }, games: 2 }), 'prompt');
  assert.equal(welcomeGate({ ...at, state: { state: 'none' }, status: 'dismissed' }), 'finish');
  assert.deepEqual(calls, [['user_identity', {}]]);
});

test('setProfileName keeps the status text and accent', async () => {
  answers.set('my_documents', { profile: { displayName: 'Old', statusText: 'Busy', accent: '#112233' }, presence: null });
  await api.setProfileName('Sam');
  assert.deepEqual(calls, [
    ['my_documents', {}],
    ['set_profile', { input: { displayName: 'Sam', statusText: 'Busy', accent: '#112233' } }],
  ]);
  calls.length = 0;
  answers.set('my_documents', { profile: null });
  await api.setProfileName('Sam');
  assert.deepEqual(JSON.parse(JSON.stringify(calls[1])), ['set_profile', { input: { displayName: 'Sam' } }]);
});

test('beta.12 identity calls reject lapis.needsCore without invoking', async () => {
  for (const call of [
    () => api.setStoreId('steam', '42'),
    () => api.storeIds(),
    () => api.planStoreIdMigration('steam', '1', '2'),
    () => api.migrateStoreId('steam', '1', '2'),
  ]) {
    await assert.rejects(call(), (error: { code: string }) => error.code === 'lapis.needsCore');
  }
  assert.deepEqual(calls, []);
});
