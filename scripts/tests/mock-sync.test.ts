import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockSync } from '../../src/lib/adapter/mock-sync.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);
const fail = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string; data?: { paths?: string[]; code?: string } }) => error);

const games = Array.from({ length: 5 }, (_, index) => ({ id: `game-${index}` }) as GameEntity);

function rig(empty = false) {
  const events: EngineEvent[] = [];
  const api = createMockSync({ games: () => games, emit: (event) => void events.push(event), empty });
  return { api, events };
}

test('sample: two remotes, three devices, one conflict, nodes and a pending action', async () => {
  const { api } = rig();
  const remotes = await api.remotes();
  assert.deepEqual(remotes.map((r) => [r.name, r.extensionId, r.status.state]), [
    ['Google Drive', 'lapis-remote-store', 'ok'], ['S3 bucket', 'lapis-remote-s3', 'authRequired'],
  ]);
  assert.equal(remotes[0].datasets.length, 6);
  assert.equal(remotes[0].status.usedBytes, 1_200_000_000);
  assert.equal(remotes[0].status.quotaBytes, 15_000_000_000);
  assert.deepEqual(remotes[1].datasets, ['saves']);
  assert.equal(remotes[1].status.action, 'authorize');
  const devices = await api.devices();
  assert.deepEqual(devices.map((d) => [d.name, d.isThisDevice]), [['Desktop', true], ['Steam Deck', false], ['Laptop', false]]);
  const conflicts = await api.listConflicts();
  assert.deepEqual(conflicts.map((c) => c.gameId), ['game-3']);
  assert.equal((await api.listConflicts('game-0')).length, 0);
  const nodes = await api.saveNodes('game-0');
  assert.equal(new Set(nodes.map((n) => n.deviceId)).size, 2);
  assert.equal(nodes.filter((n) => !n.blobsLocal).length, 1);
  const pending = await api.pendingActions('game-0');
  assert.equal(pending.length, 1);
  assert.equal(pending[0].fromDeviceName, 'Steam Deck');
  assert.equal((await api.syncStatus()).conflicts, 1);
});

test('empty: no remotes, only this device, nothing pending', async () => {
  const { api } = rig(true);
  assert.deepEqual(await api.remotes(), []);
  assert.deepEqual((await api.devices()).map((d) => d.isThisDevice), [true]);
  assert.deepEqual(await api.listConflicts(), []);
  assert.deepEqual(await api.pendingActions('game-0'), []);
  assert.deepEqual(await api.saveNodes('game-0'), []);
  const status = await api.syncStatus();
  assert.equal(status.state, 'disabled');
  assert.equal(status.pendingOps, 0);
});

test('add_remote with a missing field is sync.invalidRemoteConfig with the paths, nothing added', async () => {
  const { api, events } = rig();
  const bad = await fail(api.addRemote('lapis-remote-s3', { bucket: 'b' }));
  assert.equal(bad?.code, 'sync.invalidRemoteConfig');
  assert.deepEqual(bad?.data?.paths, ['/region']);
  assert.equal((await api.remotes()).length, 2);
  assert.equal(events.length, 0);
  assert.equal(await code(api.addRemote('nope', {})), 'extension.notFound');
  const added = await api.addRemote('lapis-remote-s3', { bucket: 'b', region: 'r' }, 'Mine');
  assert.equal(added.name, 'Mine');
  assert.ok(events.some((e) => e.type === 'remotesChanged'));
});

test('remote_call allows five methods, refuses the rest and unknown remotes', async () => {
  const { api } = rig();
  for (const method of ['x.ping', 'configure', 'initialize', '']) {
    assert.equal(await code(api.remoteCall('lapis-remote-store', 'remote-gdrive', method as 'status')), 'extension.callNotAllowed');
  }
  assert.equal(await code(api.remoteCall('lapis-remote-store', 'nope', 'status')), 'sync.remoteNotFound');
  assert.equal(await code(api.remoteCall('lapis-remote-s3', 'remote-gdrive', 'status')), 'sync.remoteNotFound');
  const status = await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'status') as { state: string };
  assert.equal(status.state, 'ok');
});

test('unlock with the wrong passphrase is sync.remoteFailed with remote.wrong-passphrase', async () => {
  const { api } = rig();
  await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'lock');
  const bad = await fail(api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'wrong' }));
  assert.equal(bad?.code, 'sync.remoteFailed');
  assert.equal(bad?.data?.code, 'remote.wrong-passphrase');
  assert.equal((await api.remotes())[0].status.state, 'locked');
  await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'right' });
  assert.equal((await api.remotes())[0].status.state, 'ok');
});

test('resolve_conflict removes the conflict and emits conflictResolved', async () => {
  const { api, events } = rig();
  assert.equal(await code(api.resolveConflict('nope', 'keepLocal')), 'sync.conflictNotFound');
  const [conflict] = await api.listConflicts();
  const result = await api.resolveConflict(conflict.id, 'keepBoth');
  assert.ok(result.saveId);
  assert.deepEqual(await api.listConflicts(), []);
  const event = events.find((e) => e.type === 'conflictResolved');
  assert.ok(event && event.type === 'conflictResolved' && event.conflictId === conflict.id && event.gameId === 'game-3');
  assert.equal(await code(api.resolveConflict(conflict.id, 'keepLocal')), 'sync.conflictNotFound');
});

test('forget_device refuses this device, forgets another and emits devicesChanged', async () => {
  const { api, events } = rig();
  assert.equal(await code(api.forgetDevice('dev-desktop')), 'sync.thisDevice');
  await api.forgetDevice('dev-laptop');
  await api.forgetDevice('dev-laptop');
  assert.equal((await api.devices()).length, 2);
  assert.equal(events.filter((e) => e.type === 'devicesChanged').length, 1);
  await api.setDeviceName('Desktop');
  assert.equal(events.filter((e) => e.type === 'devicesChanged').length, 1);
  assert.equal(await code(api.setDeviceName('  ')), 'sync.invalidDeviceName');
});

test('authorize moves the S3 remote from authRequired to ok', async () => {
  const { api, events } = rig();
  assert.equal((await api.remotes())[1].status.state, 'authRequired');
  assert.equal(await code(api.syncNow('remote-s3')), 'sync.remoteFailed');
  await api.remoteCall('lapis-remote-s3', 'remote-s3', 'authorize');
  assert.equal((await api.remotes())[1].status.state, 'ok');
  assert.ok(events.some((e) => e.type === 'remotesChanged'));
  const report = await api.syncNow('remote-s3');
  assert.equal(report.remotes[0].state, 'synced');
  assert.ok(events.some((e) => e.type === 'syncStateChanged' && e.state === 'synced'));
});

test('actions: accept and reject need a pending id; fetch_save makes blobs local', async () => {
  const { api, events } = rig();
  assert.equal(await code(api.acceptActions('game-0', ['nope'])), 'sync.actionNotPending');
  await api.acceptActions('game-0', ['tool']);
  assert.deepEqual(await api.pendingActions('game-0'), []);
  assert.equal(await code(api.rejectActions('game-0', ['tool'])), 'sync.actionNotPending');
  await api.fetchSave('game-0', 'sv-3');
  assert.ok((await api.saveNodes('game-0')).every((n) => n.blobsLocal));
  assert.ok(events.some((e) => e.type === 'saveFetchProgress'));
  assert.equal(await code(api.fetchSave('game-0', 'nope')), 'saves.snapshotMissing');
});
