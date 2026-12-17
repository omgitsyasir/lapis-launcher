// The live identity adapter against a stubbed Tauri `invoke`: no app and no engine.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { tauriUserIdentity as api } from '../../src/lib/adapter/tauri-user-identity.ts';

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

test('each beta.11 identity call invokes its command with camelCase args', async () => {
  for (const command of ['user_identity', 'create_identity', 'complete_join']) answers.set(command, ready);
  const read = await api.userIdentity();
  assert.ok(read.state === 'ready');
  assert.deepEqual(read.devices, [{ deviceId: 'd', name: 'PC', os: 'Windows', isThisDevice: true, via: [] }]);
  await api.createIdentity();
  await api.beginJoin();
  await api.completeJoin('r');
  await api.cancelJoin('r');
  await api.approveJoin('r', 'c');
  await api.rejectJoin('r');
  await api.joinRequests();
  const input = { platform: 'steam', userId: '76561197960265770', accountId: '42' };
  await api.setStoreIdentity(input);
  assert.deepEqual(calls, [
    ['user_identity', {}],
    ['create_identity', {}],
    ['begin_join', {}],
    ['complete_join', { requestId: 'r' }],
    ['reject_join', { requestId: 'r' }],
    ['approve_join', { requestId: 'r', code: 'c' }],
    ['reject_join', { requestId: 'r' }],
    ['join_requests', {}],
    ['set_store_identity', { input }],
  ]);
});

test('restoreIdentity sends a byte kit as base64url', async () => {
  answers.set('restore_identity', ready);
  await api.restoreIdentity([0xfb, 0xff, 0xbf], 'p');
  await api.restoreIdentity('AAAA-BBBB', 'p');
  assert.deepEqual(calls, [
    ['restore_identity', { kit: '-_-_', passphrase: 'p' }],
    ['restore_identity', { kit: 'AAAA-BBBB', passphrase: 'p' }],
  ]);
});

test('exportRecoveryKit decodes the bytes', async () => {
  answers.set('export_recovery_kit', { bytes: '-_-_', text: 'AAAA-BBBB' });
  assert.deepEqual(await api.exportRecoveryKit('p'), { bytes: [0xfb, 0xff, 0xbf], text: 'AAAA-BBBB' });
  assert.deepEqual(calls, [['export_recovery_kit', { passphrase: 'p' }]]);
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

test('initialSyncStatus reads initialPullDone and reports no friends row', async () => {
  answers.set('sync_status', { initialPullDone: { identity: true, library: false, saves: true, playtime: true } });
  assert.deepEqual(await api.initialSyncStatus(), [
    { dataset: 'identity', done: true },
    { dataset: 'library', done: false },
    { dataset: 'saves', done: true },
  ]);
  assert.deepEqual(calls, [['sync_status', {}]]);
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
