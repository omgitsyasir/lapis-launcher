import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { friendsOptionsFromSearch } from '../../src/lib/adapter/mock-friend-events.ts';
import { NO_SEND, sendFlagsFromSearch, sendSeeds, type SendFlags } from '../../src/lib/adapter/mock-friend-send.ts';
import { createMockFriendsStack } from '../../src/lib/adapter/mock-friends.ts';
import { createMockP2p } from '../../src/lib/adapter/mock-p2p.ts';
import { createMockUserIdentity } from '../../src/lib/adapter/mock-user-identity.ts';
import { friendForOffer, sendPlan } from '../../src/lib/friend-send.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { userIdFor } from '../../src/lib/mock/friend-people.ts';
import { mockFriends, withMockP2p } from '../../src/lib/mock/p2p.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
const flags = (patch: Partial<SendFlags>): SendFlags => ({ ...NO_SEND, ...patch });

function game(id: string, title: string, state: string): GameEntity {
  return {
    id, canonicalId: `local:${id}`, title, state, stateDetail: null, installDir: `C:\\Games\\${title}`,
    installOrigin: 'Transfer', installSizeBytes: 1e9, overlay: { layers: [] }, actions: [], savePaths: [],
    playtime: { devices: {} }, metadata: { developers: [], genres: [] }, artwork: { images: [] },
    capabilities: { canPlay: true, canUninstall: true, canShareP2P: false, canConfigureOverlay: false, setup: 'ready' },
  } as unknown as GameEntity;
}

/** The mock p2p with a send scene, switched on by the scene and waited for. */
async function p2pRig(send: Partial<SendFlags>, stepMs = 20, lateMs = 3000) {
  const games = [game('tidewake', 'Tidewake', 'Installed'), game('verdant', 'Verdant Hollow', 'Running')];
  const events: EngineEvent[] = [];
  const mock = createMockP2p({
    games: () => games,
    game: (id) => games.find((item) => item.id === id) ?? assert.fail('no such game'),
    jobs: () => [],
    overview: withMockP2p(mockExtensions()),
    emit: (event) => void events.push(event),
    installFile: async () => assert.fail('no installs'),
  }, false, sendSeeds(flags(send), stepMs, lateMs));
  assert.equal((await mock.api.p2pStatus()).state, 'starting');
  await wait(1100);
  assert.equal((await mock.api.p2pStatus()).state, 'running');
  return { ...mock, games };
}

function friendsRig(send: Partial<SendFlags>) {
  const emit = () => undefined;
  const identity = createMockUserIdentity({ emit, initial: 'ready', games: () => [] }).api;
  return createMockFriendsStack({
    emit, games: () => [], details: () => new Map(), identity, ownSteamAccountId: async () => '1',
    options: { send: flags(send), eventMs: 5, acceptMs: 10 },
  });
}

const tamsin = async (send: Partial<SendFlags>) => {
  const rig = friendsRig(send);
  const found = (await rig.api.friends()).find((item) => item.userId === userIdFor('tamsin'));
  rig.dispose();
  return found;
};

test('sendFlagsFromSearch: known flags, unknown ones ignored, mixed with the other friends flags', () => {
  assert.deepEqual(sendFlagsFromSearch(''), NO_SEND);
  assert.deepEqual(sendFlagsFromSearch('?friends=send-one'), flags({ sendOne: true }));
  const all = 'send-one,send-many,send-offline,send-nopath,offer,offer-later,sending,sent';
  assert.ok(Object.values(sendFlagsFromSearch(`?friends=${all}`)).every(Boolean));
  assert.deepEqual(sendFlagsFromSearch('?friends=send-many,incoming,bogus, sent '), flags({ sendMany: true, sent: true }));
  const options = friendsOptionsFromSearch('?friends=live,offer,bogus');
  assert.deepEqual([options.live, options.send.offer, options.send.sendOne], [true, true, false]);
  assert.equal(options.eventMs, 2_000);
});

test('devices per flag: Tamsin has one device, two with send-many; no flag keeps the old shape', async () => {
  assert.deepEqual((await tamsin({}))?.devices, [{ deviceId: 'device-tamsin', transportIds: [{ kind: 'p2p', id: 'p2p-tamsin' }], direct: true }]);
  const one = await tamsin({ sendOne: true });
  assert.deepEqual(one?.devices.map((item) => item.transportIds[0]?.id), ['TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU']);
  const many = await tamsin({ sendMany: true });
  assert.deepEqual(many?.devices.map((item) => item.transportIds[0]?.id), ['TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU', 'HX2PL9A-8MVKD3Q-RT5ZW7N-CJ4B6YE']);
  assert.equal((await tamsin({ sendOffline: true }))?.devices.length, 1);
  const rig = friendsRig({ sendNopath: true, sendMany: true });
  const list = await rig.api.friends();
  assert.equal(list.find((item) => item.userId === userIdFor('tamsin'))?.devices.length, 1);
  assert.deepEqual(list.find((item) => item.userId === userIdFor('pip'))?.devices[0]?.transportIds, [{ kind: 'p2p', id: 'p2p-pip' }]);
  assert.deepEqual(list.find((item) => item.state === 'incoming')?.devices, []);
  rig.dispose();
});

test('the daemon list and the verdicts follow each scene', async () => {
  const verdict = async (send: Partial<SendFlags>, who: string) => {
    const rig = await p2pRig(send);
    const friends = friendsRig(send);
    const list = await friends.api.friends();
    friends.dispose();
    const found = list.find((item) => item.userId === userIdFor(who))!;
    return sendPlan(found, await rig.api.p2pFriends(), true);
  };
  const [one, many, offline, dialing, pip, orla, wren] = await Promise.all([
    verdict({ sendOne: true }, 'tamsin'), verdict({ sendMany: true }, 'tamsin'), verdict({ sendOffline: true }, 'tamsin'),
    verdict({ sendNopath: true }, 'tamsin'), verdict({ sendOne: true }, 'pip'), verdict({ sendOne: true }, 'orla'),
    verdict({ sendOne: true }, 'wren-a'),
  ]);
  assert.equal(one.verdict, 'ready');
  assert.deepEqual([many.verdict, many.reachable.map((item) => item.reach)], ['pick', ['direct', 'relayed']]);
  assert.equal(offline.verdict, 'offline');
  assert.deepEqual([dialing.verdict, dialing.reason], ['no-path', 'not-connected']);
  assert.equal(pip.verdict, 'elsewhere');
  // Orla is direct and disconnected; Wren's device is a peer here that has not been seen directly.
  assert.deepEqual([orla.verdict, orla.devices.length], ['offline', 1]);
  assert.deepEqual([wren.verdict, wren.devices.length], ['offline', 0]);
});

test('no send flag: the daemon list and offers are what they were, and the service stays off', async () => {
  const games = [game('tidewake', 'Tidewake', 'Installed')];
  const mock = createMockP2p({
    games: () => games, game: () => games[0]!, jobs: () => [], overview: withMockP2p(mockExtensions()),
    emit: () => undefined, installFile: async () => assert.fail('no installs'),
  }, false);
  assert.equal((await mock.api.p2pStatus()).state, 'unavailable');
  await mock.api.p2pSetEnabled(true);
  await wait(1100);
  // The own device the devices half lists with them is not part of this change.
  const held = (await mock.api.p2pFriends()).filter((item) => item.deviceId !== 'MOCK-DEVICE-LAPTOP');
  assert.deepEqual(held, mockFriends());
  assert.deepEqual((await mock.api.p2pIncoming()).map((item) => item.offerId), ['offer-game-1', 'offer-ext-1']);
  assert.deepEqual(await mock.api.p2pOutgoing(), []);
});

test('offer: a pending game offer from Tamsin stays pending after the timers have run, and maps to her', async () => {
  const { api } = await p2pRig({ offer: true });
  await wait(300);
  const offer = (await api.p2pIncoming()).find((item) => item.offerId === 'offer-friend-game-1');
  assert.equal(offer?.state, 'pending');
  assert.equal(offer?.kind, 'game');
  const friends = friendsRig({ offer: true });
  const sender = friendForOffer(offer!.from.deviceId, await friends.api.friends());
  friends.dispose();
  assert.deepEqual([sender?.userId, sender?.state], [userIdFor('tamsin'), 'friend']);
  assert.deepEqual((await api.p2pOutgoing()), []);
});

test('accept then install: receiving, ready, installed (never running); decline removes the offer', async () => {
  const { api, games } = await p2pRig({ offer: true });
  await api.p2pAccept('offer-friend-game-1');
  const received = (await api.p2pIncoming()).find((item) => item.offerId === 'offer-friend-game-1');
  assert.equal(received?.state, 'ready');
  await assert.rejects(api.p2pAccept('offer-friend-game-1'), { code: 'p2p.bad-offer' });
  await api.p2pInstallGame('offer-friend-game-1', 'C:\\Games');
  await wait(4600);
  const installed = games.find((item) => item.title === 'Moorhen Meadow');
  assert.equal(installed?.state, 'Installed');
  assert.notEqual(installed?.state, 'Running');
  await api.p2pDecline('offer-game-1');
  assert.ok(!(await api.p2pIncoming()).some((item) => item.offerId === 'offer-game-1'));
});

test('sending runs on to 100% and sent starts there', async () => {
  const sending = await p2pRig({ sending: true });
  const first = (await sending.api.p2pOutgoing())[0]?.friends[0];
  assert.equal(first?.deviceId, 'TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU');
  assert.ok(first!.bytesDone! < first!.bytesTotal!);
  assert.equal(Math.round((first!.bytesDone! / first!.bytesTotal!) * 100), 45);
  await wait(300);
  const done = (await sending.api.p2pOutgoing())[0]?.friends[0];
  assert.equal(done?.bytesDone, done?.bytesTotal);
  const sent = await p2pRig({ sent: true });
  await wait(100);
  const stay = (await sent.api.p2pOutgoing())[0]?.friends[0];
  assert.equal(stay?.bytesDone, stay?.bytesTotal);
});

test('a game offered through p2pOfferGame now uploads on to 100%, to the one id given', async () => {
  const { api } = await p2pRig({ sendOne: true });
  await assert.rejects(api.p2pOfferGame('verdant', ['TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU']), { code: 'p2p.game-running' });
  await api.p2pOfferGame('tidewake', ['TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU']);
  const share = (await api.p2pOutgoing()).find((item) => item.gameId === 'tidewake');
  assert.deepEqual(share?.friends.map((item) => [item.deviceId, item.name]), [['TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU', null]]);
  await wait(4400);
  const after = (await api.p2pOutgoing()).find((item) => item.gameId === 'tidewake')?.friends[0];
  assert.equal(after?.bytesDone, after?.bytesTotal);
});

test('offer-later: a new friend offer arrives after the service runs, raises the event, and stays pending', async () => {
  const { api } = await p2pRig({ offerLater: true }, 20, 150);
  const heard: string[] = [];
  await api.subscribeP2p((event) => void heard.push(event.type));
  const before = (await api.p2pIncoming()).map((item) => item.offerId);
  assert.ok(!before.includes('offer-friend-game-2'));
  await wait(400);
  assert.ok(heard.includes('incomingChanged'));
  const late = (await api.p2pIncoming()).find((item) => item.offerId === 'offer-friend-game-2');
  assert.deepEqual([late?.state, late?.kind, late?.from.deviceId], ['pending', 'game', 'TQF3K7M-LW2RXPA-9CBNH4D-ZE6Y1GU']);
  // The launcher's toast path: a friend's device raises it, and the store only navigates.
  const friends = friendsRig({ offerLater: true });
  assert.equal(friendForOffer(late!.from.deviceId, await friends.api.friends())?.state, 'friend');
  friends.dispose();
  await wait(300);
  assert.equal((await api.p2pIncoming()).find((item) => item.offerId === 'offer-friend-game-2')?.state, 'pending');
  const store = readFileSync('src/lib/stores/p2p-offers.svelte.ts', 'utf8');
  assert.match(store, /this\.#seen && !this\.#known\.has\(offer\.offerId\)[\s\S]*#tellAboutFriend/);
  assert.ok(!/p2pAccept|\.accept\(/.test(store.slice(store.indexOf('#tellAboutFriend(offer'), store.indexOf('async readOutgoing'))));
});

test('the send flow never manages friend peers', async () => {
  const { api } = await p2pRig({ sendMany: true });
  const called: string[] = [];
  const spied = new Proxy(api, {
    get: (target, key) => {
      const value = Reflect.get(target, key);
      if (typeof value !== 'function') return value;
      return (...args: unknown[]) => {
        called.push(String(key));
        return value.apply(target, args);
      };
    },
  });
  const before = (await api.p2pFriends()).map((item) => [item.deviceId, item.role]);
  const friends = friendsRig({ sendMany: true });
  const list = await friends.api.friends();
  friends.dispose();
  const running = (await spied.p2pStatus()).state === 'running';
  const peers = await spied.p2pFriends();
  const plan = sendPlan(list.find((item) => item.userId === userIdFor('tamsin'))!, peers, running);
  await spied.p2pOfferGame('tidewake', [plan.reachable[0]!.p2pId]);
  await spied.p2pOutgoing();
  assert.deepEqual(called, ['p2pStatus', 'p2pFriends', 'p2pOfferGame', 'p2pOutgoing']);
  assert.deepEqual((await api.p2pFriends()).map((item) => [item.deviceId, item.role]), before);
  // The store and dialogs cannot run under node, so their sources are held to the same rule.
  const flow = [
    'friend-send.ts', 'stores/friend-send.svelte.ts', 'components/friends/SendGameDialog.svelte',
    'components/friends/SendFriendPicker.svelte', 'components/friends/SendDevicePicker.svelte',
    'components/friends/SendGamePicker.svelte', 'components/friends/SendNotReady.svelte', 'components/views/SendDialog.svelte',
  ];
  const manages = /api\.p2p(Pair|Device|Remove|Rename|Forget)|p2p\.(startPairing|accept|renameFriend|removeFriend|forgetDevice)\b|forgetDevice\(|removeFriend\(/;
  for (const path of flow) assert.ok(!manages.test(readFileSync(`src/lib/${path}`, 'utf8')), path);
  const store = readFileSync('src/lib/stores/p2p-offers.svelte.ts', 'utf8');
  const offer = store.slice(store.indexOf('offerGame ='), store.indexOf('offerExtension ='));
  assert.match(offer, /api\.p2pOfferGame/);
  assert.ok(!manages.test(offer));
});
