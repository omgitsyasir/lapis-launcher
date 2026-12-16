import assert from 'node:assert/strict';
import { test } from 'node:test';
import { SIGN_IN_MS, createMockSync } from '../../src/lib/adapter/mock-sync.ts';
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

test('sample: four remotes (three of them clouds), two devices, one conflict, nodes and a pending action', async () => {
  const { api } = rig();
  const remotes = await api.remotes();
  assert.deepEqual(remotes.map((r) => [r.name, r.extensionId, r.status.state]), [
    ['Google Drive', 'lapis-remote-store', 'ok'], ['S3 bucket', 'lapis-remote-store', 'authRequired'],
    ['OneDrive', 'lapis-remote-store', 'authRequired'], ['My devices', 'lapis-p2p-sync', 'degraded'],
  ]);
  assert.deepEqual(remotes.map((r) => r.config.backend), ['gdrive', 's3', 'onedrive', undefined]);
  assert.equal(remotes[0].datasets.length, 6);
  assert.equal(remotes[0].status.usedBytes, 1_200_000_000);
  assert.equal(remotes[0].status.quotaBytes, 15_000_000_000);
  assert.deepEqual(remotes[1].datasets, ['saves']);
  assert.equal(remotes[1].status.action, 'editConfig');
  assert.equal(remotes[2].status.action, 'authorize');
  const devices = await api.devices();
  assert.deepEqual(devices.map((d) => [d.name, d.isThisDevice]), [['Desktop', true], ['Steam Deck', false]]);
  const conflicts = await api.listConflicts();
  assert.deepEqual(conflicts.map((c) => c.gameId), ['game-4']);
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
  const bad = await fail(api.addRemote('lapis-remote-store', { backend: 's3', region: 'r' }));
  assert.equal(bad?.code, 'sync.invalidRemoteConfig');
  assert.deepEqual(bad?.data?.paths, ['/bucket']);
  const nothing = await fail(api.addRemote('lapis-remote-store', {}));
  assert.deepEqual(nothing?.data?.paths, ['/backend']);
  assert.equal((await api.remotes()).length, 4);
  assert.equal(events.length, 0);
  assert.equal(await code(api.addRemote('nope', {})), 'extension.notFound');
  const added = await api.addRemote('lapis-remote-store', { backend: 'fs', root: 'D:/Saves', encryption: 'none' }, 'Mine');
  assert.equal(added.name, 'Mine');
  assert.equal(added.status.state, 'ok');
  assert.ok(events.some((e) => e.type === 'remotesChanged'));
});

test('remote_call allows five methods, refuses the rest and unknown remotes', async () => {
  const { api } = rig();
  for (const method of ['x.ping', 'configure', 'initialize', '']) {
    assert.equal(await code(api.remoteCall('lapis-remote-store', 'remote-gdrive', method as 'status')), 'extension.callNotAllowed');
  }
  assert.equal(await code(api.remoteCall('lapis-remote-store', 'nope', 'status')), 'sync.remoteNotFound');
  assert.equal(await code(api.remoteCall('lapis-other', 'remote-gdrive', 'status')), 'sync.remoteNotFound');
  const status = await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'status') as { state: string };
  assert.equal(status.state, 'ok');
});

test('unlock with the wrong passphrase is sync.remoteFailed with remote.wrong-passphrase', async () => {
  const { api } = rig();
  await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'lock');
  const bad = await fail(api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'wrong', create: false }));
  assert.equal(bad?.code, 'sync.remoteFailed');
  assert.equal(bad?.data?.code, 'remote.wrong-passphrase');
  assert.equal((await api.remotes())[0].status.state, 'locked');
  await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'right', create: false });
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
  assert.ok(event && event.type === 'conflictResolved' && event.conflictId === conflict.id && event.gameId === 'game-4');
  assert.equal(await code(api.resolveConflict(conflict.id, 'keepLocal')), 'sync.conflictNotFound');
});

test('resolve_conflict is game.running while the game runs, and marks the game synced after', async () => {
  const { api } = rig();
  const game = games[4]!;
  const [conflict] = await api.listConflicts();
  game.state = 'Running';
  assert.equal(await code(api.resolveConflict(conflict.id, 'keepLocal')), 'game.running');
  assert.equal((await api.listConflicts()).length, 1);
  game.state = 'Installed';
  await api.resolveConflict(conflict.id, 'keepLocal');
  assert.equal(game.sync?.state, 'synced');
});

test('forget_device refuses this device, forgets another and emits devicesChanged', async () => {
  const { api, events } = rig();
  assert.equal(await code(api.forgetDevice('dev-desktop')), 'sync.thisDevice');
  await api.forgetDevice('dev-deck');
  await api.forgetDevice('dev-deck');
  assert.equal((await api.devices()).length, 1);
  assert.equal(events.filter((e) => e.type === 'devicesChanged').length, 1);
  await api.setDeviceName('Desktop');
  assert.equal(events.filter((e) => e.type === 'devicesChanged').length, 1);
  assert.equal(await code(api.setDeviceName('  ')), 'sync.invalidDeviceName');
});

test('authorize returns a sign-in address and connects the remote when the sign-in finishes', async () => {
  const { api, events } = rig();
  assert.equal((await api.remotes())[2].status.state, 'authRequired');
  assert.equal(await code(api.syncNow('remote-onedrive')), 'sync.remoteFailed');
  const answer = await api.remoteCall('lapis-remote-store', 'remote-onedrive', 'authorize') as { authUrl: string };
  assert.ok(answer.authUrl.startsWith('https://'));
  assert.equal((await api.remotes())[2].status.state, 'authRequired');
  await new Promise((done) => setTimeout(done, SIGN_IN_MS + 100));
  assert.equal((await api.remotes())[2].status.state, 'ok');
  assert.ok(events.some((e) => e.type === 'remotesChanged'));
  const report = await api.syncNow('remote-onedrive');
  assert.equal(report.remotes[0].state, 'synced');
  assert.ok(events.some((e) => e.type === 'syncStateChanged' && e.state === 'synced'));
});

test('an encrypted remote asks for a passphrase after sign-in; none skips it', async () => {
  const { api } = rig();
  const added = await api.addRemote('lapis-remote-store', { backend: 'dropbox' });
  assert.equal(added.status.action, 'authorize');
  await api.remoteCall('lapis-remote-store', added.remoteId, 'authorize');
  await new Promise((done) => setTimeout(done, SIGN_IN_MS + 100));
  const waiting = (await api.remotes()).find((r) => r.remoteId === added.remoteId);
  assert.deepEqual([waiting?.status.state, waiting?.status.action], ['locked', 'create']);
  assert.equal(await code(api.remoteCall('lapis-remote-store', added.remoteId, 'unlock', { passphrase: '', create: true })), 'sync.remoteFailed');
  // Waiting for its first passphrase, "wrong" is just a passphrase: create sets it.
  await api.remoteCall('lapis-remote-store', added.remoteId, 'unlock', { passphrase: 'wrong', create: true });
  assert.equal((await api.remotes()).find((r) => r.remoteId === added.remoteId)?.status.state, 'ok');
  const plain = await api.addRemote('lapis-remote-store', { backend: 'fs', root: 'D:/x', encryption: 'none' });
  assert.equal(plain.status.state, 'ok');
  const sealed = await api.addRemote('lapis-remote-store', { backend: 'fs', root: 'D:/y' });
  assert.deepEqual([sealed.status.state, sealed.status.action], ['locked', 'create']);
});

test('create is refused once a passphrase is set; unlock never creates', async () => {
  const { api } = rig();
  const again = await fail(api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'x', create: true }));
  assert.equal(again?.data?.code, 'remote.passphrase-exists');
  await api.remoteCall('lapis-remote-store', 'remote-gdrive', 'lock');
  const created = await fail(api.remoteCall('lapis-remote-store', 'remote-gdrive', 'unlock', { passphrase: 'x', create: true }));
  assert.equal(created?.data?.code, 'remote.passphrase-exists');
});

test('openExternalUrl takes https addresses only', async () => {
  const { api } = rig();
  await api.openExternalUrl('https://example.com/a?b=c');
  for (const url of ['http://example.com', 'file:///x', 'https://', 'https://a b', 'https://a"b', 'javascript:1', '']) {
    assert.equal(await code(api.openExternalUrl(url)), 'url.invalid', url);
  }
});

test('S3 without keys asks for Edit settings; both keys move it to ok and stay out of the config', async () => {
  const { api } = rig();
  const before = (await api.remotes())[1];
  assert.equal(before.status.action, 'editConfig');
  assert.deepEqual(before.secretsSet, []);
  const keys = { ...before.config, accessKeyId: 'AKIA', secretAccessKey: 'shh' };
  const after = await api.updateRemote('remote-s3', keys);
  assert.equal(after.status.state, 'ok');
  assert.deepEqual(after.secretsSet, ['/secretAccessKey']);
  assert.equal('secretAccessKey' in after.config, false);
  const kept = await api.updateRemote('remote-s3', { ...after.config, region: 'us-east-1' });
  assert.deepEqual(kept.secretsSet, ['/secretAccessKey']);
});

test('only the first key does not fix an S3 remote; a new client id asks to sign in again', async () => {
  const { api } = rig();
  const half = await api.updateRemote('remote-s3', { backend: 's3', bucket: 'b', accessKeyId: 'AKIA' });
  assert.equal(half.status.action, 'editConfig');
  const drive = await api.updateRemote('remote-gdrive', { backend: 'gdrive', clientId: 'mine' });
  assert.equal(drive.status.action, 'authorize');
});

test('remote_schema is the store manifest\'s; an unknown extension is not found', async () => {
  const { api } = rig();
  const schema = await api.remoteSchema('lapis-remote-store');
  assert.deepEqual(schema.instanceSchema.properties?.backend?.enum, ['s3', 'gdrive', 'onedrive', 'dropbox', 'webdav', 'fs']);
  assert.equal(await code(api.remoteSchema('nope')), 'extension.notFound');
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

test('the device group goes to each header state and syncs without a pass error', async () => {
  const { api } = rig();
  const group = async () => (await api.remotes()).find((r) => r.extensionId === 'lapis-p2p-sync');
  api.setGroupMood('notConfigured');
  assert.equal((await group())?.status.code, 'remote.daemon-not-configured');
  api.setGroupMood('offline');
  assert.equal((await group())?.status.state, 'offline');
  api.setGroupMood('degraded');
  assert.equal((await group())?.status.state, 'degraded');
  const report = await api.syncNow();
  assert.equal(report.remotes.find((r) => r.remoteId === 'remote-devices')?.state, 'synced');
});
