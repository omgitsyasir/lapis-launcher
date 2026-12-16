import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockP2p } from '../../src/lib/adapter/mock-p2p.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { withMockP2p } from '../../src/lib/mock/p2p.ts';
import type { GameEntity } from '../../src/lib/types.ts';

const code = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string }) => error.code);
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** A mock with the peer-to-peer service switched on and running. */
async function rig(empty = false) {
  const overview = withMockP2p(mockExtensions());
  const mock = createMockP2p({
    games: () => [] as GameEntity[],
    game: () => { throw new Error('no games'); },
    jobs: () => [],
    overview,
    emit: () => undefined,
    installFile: async () => { throw new Error('no installs'); },
  }, empty);
  await mock.api.p2pSetEnabled(true);
  await wait(1100);
  assert.equal((await mock.api.p2pStatus()).state, 'running');
  return mock;
}

test('sample: Steam Deck is linked, the unfinished Laptop is flagged, friends hold no full peer', async () => {
  const { api } = await rig();
  const devices = await api.p2pDevices();
  assert.deepEqual(devices.map((d) => [d.name, d.role, d.linking]), [
    ['Steam Deck', 'full', false], ['Laptop', 'restricted', true],
  ]);
  const friends = await api.p2pFriends();
  assert.ok(friends.every((f) => f.role === 'restricted'));
  assert.ok(!friends.some((f) => f.name === 'Steam Deck'));
  const members = await api.p2pDeviceMembers();
  assert.deepEqual(members.map((m) => [m.name, m.engineDeviceId]), [['Steam Deck', 'dev-deck']]);
  const empty = await rig(true);
  assert.deepEqual(await empty.api.p2pDevices(), []);
  assert.deepEqual(await empty.api.p2pDeviceMembers(), []);
});

test('a device code is refused in the friend flow and a friend code in the device flow', async () => {
  const { api } = await rig();
  const device = await api.p2pDevicePairStart('code');
  const friend = await api.p2pPairStart('code');
  assert.ok(device.code?.startsWith('D-'));
  assert.ok(!friend.code?.startsWith('D-'));
  assert.equal(await code(api.p2pPairAccept(device.code ?? '')), 'p2p.deviceCode');
  const link = await api.p2pDevicePairStart('invite');
  assert.ok(link.uri?.includes('kind=device'));
  assert.equal(await code(api.p2pPairAccept(link.uri ?? '')), 'p2p.deviceCode');
  assert.equal(await code(api.p2pDevicePairAccept(friend.code ?? '')), 'p2p.notADeviceCode');
  assert.equal(await code(api.p2pDevicePairAccept('lapis://pair?v=1&id=x')), 'p2p.notADeviceCode');
  assert.equal((await api.p2pDevices()).length, 2, 'nothing was linked');
});

test('a friend session never promotes; only a device session adds a full device', async () => {
  const { api, peerPaired } = await rig();
  const friendSession = await api.p2pPairStart('code');
  const added = peerPaired(friendSession.sessionId);
  assert.equal(added?.role, 'restricted');
  assert.ok((await api.p2pFriends()).some((f) => f.deviceId === added?.deviceId));
  assert.ok(!(await api.p2pDevices()).some((d) => d.deviceId === added?.deviceId));
  assert.equal(peerPaired(friendSession.sessionId), null, 'a session completes once');
  assert.equal(peerPaired('unknown'), null);

  const deviceSession = await api.p2pDevicePairStart('code');
  const device = peerPaired(deviceSession.sessionId);
  assert.equal(device?.role, 'full');
  const listed = await api.p2pDevices();
  assert.ok(listed.some((d) => d.deviceId === device?.deviceId && d.role === 'full' && !d.linking));
  assert.ok(!(await api.p2pFriends()).some((f) => f.deviceId === device?.deviceId));
  await api.p2pDevicePairCancel('nothing');
  const cancelled = await api.p2pDevicePairStart('code');
  await api.p2pDevicePairCancel(cancelled.sessionId);
  assert.equal(peerPaired(cancelled.sessionId), null, 'a cancelled session completes nothing');
});

test('accepting a device code links the device as full; a failure leaves it unfinished', async () => {
  const { api } = await rig();
  const linked = await api.p2pDevicePairAccept('D-K7Q2-9XPM', 'Desk');
  assert.deepEqual([linked.device.name, linked.device.role, linked.promoted, linked.syncExtension],
    ['Desk', 'full', true, 'ready']);
  const failed = await api.p2pDevicePairAccept('D-K7Q2-9XPM', 'fail');
  assert.equal(failed.promoted, false);
  assert.equal(failed.device.role, 'restricted');
  const waiting = (await api.p2pDevices()).find((d) => d.deviceId === failed.device.deviceId);
  assert.equal(waiting?.linking, true);
  assert.equal(await code(api.p2pDevicePairAccept('D-wrong')), 'p2p.wrong-code');
});

test('finish linking works only for a device that is listed as unfinished', async () => {
  const { api } = await rig();
  assert.equal(await code(api.p2pDeviceFinishLinking('MOCK-DEVICE-DECK')), 'p2p.notADevicePair');
  assert.equal(await code(api.p2pDeviceFinishLinking('MOCK-FRIEND-AAAA')), 'p2p.notADevicePair');
  assert.equal(await code(api.p2pDeviceFinishLinking('nobody')), 'p2p.notADevicePair');
  const done = await api.p2pDeviceFinishLinking('MOCK-DEVICE-LAPTOP');
  assert.deepEqual([done.promoted, done.device.role], [true, 'full']);
  assert.ok((await api.p2pDevices()).every((d) => !d.linking));
  assert.ok(!(await api.p2pFriends()).some((f) => f.deviceId === 'MOCK-DEVICE-LAPTOP'));
  assert.equal(await code(api.p2pDeviceFinishLinking('MOCK-DEVICE-LAPTOP')), 'p2p.notADevicePair');
});

test('unlink keeps a friend; remove drops the device and forgets its engine id', async () => {
  const { api, forgotten } = await rig();
  await api.p2pDeviceUnlink('MOCK-DEVICE-DECK');
  assert.ok(!(await api.p2pDevices()).some((d) => d.deviceId === 'MOCK-DEVICE-DECK'));
  const friend = (await api.p2pFriends()).find((f) => f.deviceId === 'MOCK-DEVICE-DECK');
  assert.equal(friend?.role, 'restricted');
  assert.equal(await code(api.p2pDeviceUnlink('MOCK-DEVICE-DECK')), 'p2p.not-friend');

  const second = await api.p2pDevicePairAccept('D-K7Q2-9XPM', 'Desk');
  await api.p2pDeviceRemove(second.device.deviceId, 'engine-desk');
  assert.ok(!(await api.p2pDevices()).some((d) => d.deviceId === second.device.deviceId));
  assert.ok(!(await api.p2pDeviceMembers()).some((m) => m.deviceId === second.device.deviceId));
  assert.deepEqual(forgotten(), ['engine-desk']);
  assert.equal(await code(api.p2pDeviceRemove(second.device.deviceId)), 'p2p.notADevicePair');
  assert.equal(await code(api.p2pDeviceRemove('MOCK-FRIEND-AAAA')), 'p2p.notADevicePair');
  assert.ok((await api.p2pFriends()).some((f) => f.deviceId === 'MOCK-FRIEND-AAAA'), 'a friend stays');
  await api.p2pDeviceRemove('MOCK-DEVICE-LAPTOP');
  assert.deepEqual((await api.p2pDevices()).length, 0);
});
