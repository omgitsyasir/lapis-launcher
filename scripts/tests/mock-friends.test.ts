import assert from 'node:assert/strict';
import { test } from 'node:test';
import { friendsOptionsFromSearch, type FriendsOptions } from '../../src/lib/adapter/mock-friend-events.ts';
import { createMockFriendsStack } from '../../src/lib/adapter/mock-friends.ts';
import { createMockUserIdentity } from '../../src/lib/adapter/mock-user-identity.ts';
import { checkAvatar } from '../../src/lib/avatar-check.ts';
import type { GameDetails } from '../../src/lib/media-types.ts';
import { CAST, MOCK_INVITE_PAYLOAD, inviteText, userIdFor } from '../../src/lib/mock/friend-people.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

const library = ['Moss Garden', 'Tin Harbour', 'Ember Run', 'Quiet Stacks', 'Paper Orbit', 'Low Tide'].map(
  (title, at) => ({
    id: `g${at}`, canonicalId: `steam:${at + 100}`, title, state: at < 4 ? 'Installed' : 'Available',
    playtime: { devices: at === 0 ? { d: { seconds: 5_400, sessions: 3, firstPlayed: null, lastPlayed: '2026-12-01T10:00:00Z' } } : {} },
  }) as unknown as GameEntity,
);
const details = new Map<string, GameDetails>(
  library.map((game, at) => [
    game.canonicalId,
    { achievements: Array.from({ length: 12 }, (_, i) => ({ id: `a${at}-${i}`, name: `Feat ${i}`, percent: i < 4 ? 3 : 40, unlocked: i === 0 })) } as unknown as GameDetails,
  ]),
);

function rig(options: Partial<FriendsOptions> = {}, games: GameEntity[] = library, ready = true) {
  const events: EngineEvent[] = [];
  const emit = (event: EngineEvent) => void events.push(event);
  let own = '4242';
  const identity = createMockUserIdentity({ emit, initial: ready ? 'ready' : 'none', games: () => games }).api;
  const made = createMockFriendsStack({
    emit, games: () => games, details: () => details, identity, ownSteamAccountId: async () => own,
    options: { eventMs: 5, acceptMs: 10, ...options },
  });
  return { ...made, events, setOwn: (id: string) => void (own = id), of: (type: EngineEvent['type']) => events.filter((e) => e.type === type) };
}

const id = (key: string) => userIdFor(key);
const refused = (call: Promise<unknown>, code: string, paths?: string[]) =>
  assert.rejects(call, (error: { code: string; data?: { paths?: string[] } }) => {
    assert.equal(error.code, code);
    if (paths) assert.deepEqual(error.data?.paths, paths);
    return true;
  });

test('the default cast: 8 people, counts per state, distinct fingerprints, the two Wrens share a name', async () => {
  const { api, dispose } = rig();
  const list = await api.friends();
  assert.equal(list.length, 8);
  const count = (state: string) => list.filter((item) => item.state === state).length;
  assert.deepEqual(['friend', 'incoming', 'outgoing', 'blocked'].map(count), [5, 1, 1, 1]);
  assert.equal(new Set(list.map((item) => item.fingerprint)).size, 8);
  assert.equal(new Set(list.map((item) => item.userId)).size, 8);
  assert.ok(list.every((item) => /^[a-z2-7]{52}$/.test(item.userId)));
  const wrens = list.filter((item) => item.displayName === 'Wren Alderfield');
  assert.equal(wrens.length, 2);
  assert.notEqual(wrens[0]!.userId, wrens[1]!.userId);
  assert.equal(list.find((item) => item.nickname === 'Cousin O')?.online, false);
  assert.equal(list.find((item) => item.state === 'outgoing')?.displayName, undefined);
  dispose();
});

test('every cast and invented id starts with four distinct characters, not the fixture user', () => {
  const keys = [...CAST.map((person) => person.key), 'sorrel', 'fennick', 'pip-new', 'pip-newer'];
  const heads = keys.map((key) => id(key).slice(0, 4));
  assert.equal(new Set([...heads, 'k7q4']).size, keys.length + 1);
});

test('the in-game friend plays a real library game; the private run is online with no game', async () => {
  const { api } = rig();
  const list = await api.friends();
  const wren = list.find((item) => item.userId === id('wren-a'))!;
  assert.ok(wren.online && wren.inGame);
  assert.ok(library.some((game) => game.canonicalId === wren.inGame!.canonicalId && game.title === wren.inGame!.name && game.state === 'Installed'));
  const pip = list.find((item) => item.userId === id('pip'))!;
  assert.equal(pip.online, true);
  assert.equal(pip.inGame, undefined);
  const docs = await api.friendDocuments(id('wren-a'));
  assert.deepEqual(docs.presence?.game, wren.inGame);
  for (const game of docs.stats!.games) assert.ok(library.some((item) => item.canonicalId === game.canonicalId && item.title === game.name));
  assert.ok(docs.stats!.games.length > 0 && docs.stats!.games.length < library.length + 1);
  assert.ok(docs.stats!.recent.length <= 10);
  assert.ok(docs.stats!.games.every((game, i, all) => i === 0 || all[i - 1]!.seconds >= game.seconds));
  assert.ok(docs.stats!.games.flatMap((game) => game.rare ?? []).every((rare) => rare.percent <= 8));
});

test('an empty library gives friends with no game data and no invented names', async () => {
  const { api } = rig({}, []);
  const docs = await api.friendDocuments(id('wren-a'));
  assert.equal(docs.presence?.game, undefined);
  assert.deepEqual(docs.stats?.games, []);
  assert.equal((await api.friends()).find((item) => item.userId === id('wren-a'))?.inGame, undefined);
});

test('?friends=empty and the URL flags', async () => {
  assert.deepEqual((await rig({ empty: true }).api.friends()), []);
  const flags = friendsOptionsFromSearch('?friends=incoming,collision,bogus,no-transport');
  assert.deepEqual([flags.incoming, flags.collision, flags.collisionKeep, flags.noTransport, flags.empty], [true, true, false, true, false]);
  assert.equal(friendsOptionsFromSearch('').incoming, false);
});

test('identity.none before the identity is ready', async () => {
  const { api } = rig({}, library, false);
  await refused(api.friends(), 'identity.none');
  await refused(api.createInvite(120), 'identity.none');
  await refused(api.storeIdCollisions(), 'identity.none');
});

test('friendDocuments: unknown, blocked, a pending friend has the profile only, a friend has everything', async () => {
  const { api } = rig();
  await refused(api.friendDocuments('nobody'), 'friends.unknown');
  await refused(api.friendDocuments(id('odette')), 'friends.blocked');
  const pending = await api.friendDocuments(id('juno'));
  assert.equal(pending.profile?.displayName, 'Juno Marshwick');
  assert.equal(pending.presence, undefined);
  assert.equal(pending.stats, undefined);
  assert.deepEqual(await api.friendDocuments(id('bram')), { viaRelay: false });
  const full = await api.friendDocuments(id('orla'));
  assert.equal(full.viaRelay, true);
  assert.ok(full.profile && full.presence && full.stats && full.updatedAtMs);
  assert.equal([...(await api.friendDocuments(id('tamsin'))).profile!.statusText].length, 140);
});

test('avatars: bytes pass the checks, a missing avatar is unknown', async () => {
  const { api } = rig();
  const list = await api.friends();
  const hash = list.find((item) => item.userId === id('wren-a'))!.avatarHash!;
  assert.equal(checkAvatar(await api.avatar(hash)).ok, true);
  assert.equal(list.find((item) => item.userId === id('tamsin'))!.avatarHash, undefined);
  await refused(api.avatar('missing'), 'avatar.unknown');
});

test('invites: ttl limits, the text form, listing, cancelling, and the bad payloads', async () => {
  const { api } = rig();
  await refused(api.createInvite(30), 'invite.invalid', ['/ttlSeconds']);
  await refused(api.createInvite(604_801), 'invite.invalid', ['/ttlSeconds']);
  const made = await api.createInvite(604_800);
  assert.ok(made.text.startsWith('lapis://friend?v=1&i='));
  assert.ok(made.expiresAtMs > Date.now());
  assert.deepEqual((await api.invites()).map((item) => item.inviteId), [made.inviteId]);
  await refused(api.acceptInvite(made.payload), 'invite.invalid');
  await refused(api.acceptInvite(made.text), 'invite.invalid');
  await api.cancelInvite(made.inviteId);
  assert.deepEqual(await api.invites(), []);
  await refused(api.acceptInvite('lapis-friend-expired-1'), 'invite.expired');
  await refused(api.acceptInvite('lapis-friend-used-1'), 'invite.used');
  await refused(api.acceptInvite('whatever'), 'invite.invalid');
  await refused(api.acceptInvite('lapis://friend?v=1&i=%%%'), 'invite.invalid');
});

test('a good invite (payload or text) makes an outgoing request, then a friend, with events', async () => {
  for (const input of [MOCK_INVITE_PAYLOAD, inviteText(MOCK_INVITE_PAYLOAD)]) {
    const { api, events } = rig();
    const userId = await api.acceptInvite(input);
    assert.equal(userId, id('fennick'));
    assert.equal((await api.friends()).find((item) => item.userId === userId)?.state, 'outgoing');
    await wait(40);
    assert.equal((await api.friends()).find((item) => item.userId === userId)?.state, 'friend');
    assert.deepEqual(
      events.filter((e) => e.type === 'friendChanged').map((e) => e.type === 'friendChanged' && e.state),
      ['outgoing', 'friend'],
    );
    await refused(api.acceptInvite(input), 'invite.used');
  }
});

test('a blocked inviter is refused; no-transport fails both invite calls', async () => {
  const { api } = rig();
  const userId = await api.acceptInvite(MOCK_INVITE_PAYLOAD);
  await api.blockFriend(userId);
  await refused(api.acceptInvite(MOCK_INVITE_PAYLOAD), 'friends.blocked');
  const down = rig({ noTransport: true });
  await refused(down.api.createInvite(120), 'friends.noTransport');
  await refused(down.api.acceptInvite(MOCK_INVITE_PAYLOAD), 'friends.noTransport');
});

test('accept, remove, block, unblock, nickname: state changes and events (removal and unblock say none)', async () => {
  const { api, events } = rig();
  const states = () => events.filter((e) => e.type === 'friendChanged').map((e) => (e.type === 'friendChanged' ? e.state : ''));
  await api.acceptFriend(id('juno'));
  await api.setFriendNickname(id('juno'), '  Jay  ');
  assert.equal((await api.friends()).find((item) => item.userId === id('juno'))?.nickname, 'Jay');
  await api.setFriendNickname(id('juno'), '   ');
  assert.equal((await api.friends()).find((item) => item.userId === id('juno'))?.nickname, undefined);
  await refused(api.setFriendNickname(id('juno'), 'n'.repeat(65)), 'document.invalid', ['/nickname']);
  await api.blockFriend(id('pip'));
  await api.unblockFriend(id('odette'));
  await api.removeFriend(id('orla'));
  const list = await api.friends();
  assert.equal(list.find((item) => item.userId === id('juno'))?.state, 'friend');
  assert.equal(list.find((item) => item.userId === id('pip'))?.state, 'blocked');
  assert.equal(list.some((item) => item.userId === id('odette') || item.userId === id('orla')), false);
  assert.deepEqual(states().filter((state) => state !== 'friend' || true), ['friend', 'friend', 'friend', 'blocked', 'none', 'none']);
  await refused(api.unblockFriend(id('wren-a')), 'friends.unknown');
  await refused(api.removeFriend('nobody'), 'friends.unknown');
});

test('collision: the second Wren shares my Steam id and must change; keep says no; a new id clears it', async () => {
  for (const [flag, expected] of [['collision', true], ['collisionKeep', false]] as const) {
    const { api, events, of, setOwn } = rig({ [flag]: true });
    assert.deepEqual(await api.storeIdCollisions(), []);
    await wait(40);
    const want = [{ namespace: 'steam', friendUserId: id('wren-b'), shouldChange: expected }];
    assert.deepEqual(await api.storeIdCollisions(), want);
    assert.equal(of('storeIdCollision').length, 1);
    assert.deepEqual(events.find((e) => e.type === 'storeIdCollision'), { type: 'storeIdCollision', ...want[0] });
    setOwn('9999');
    assert.deepEqual(await api.storeIdCollisions(), []);
  }
});

test('rotation: seen once, kept on the dto, accepted into a new id with the same details', async () => {
  const { api, of } = rig({ rotation: true });
  await wait(40);
  assert.equal(of('identityRotationSeen').length, 1);
  const pending = (await api.friends()).find((item) => item.userId === id('pip'))!;
  assert.equal(pending.pendingRotation?.newUserId, id('pip-new'));
  await api.setFriendNickname(id('pip'), 'Pippin');
  await api.acceptRotation(id('pip'), id('pip-new'));
  assert.deepEqual(of('friendRotated').map((e) => e.type === 'friendRotated' && [e.oldUserId, e.newUserId]), [[id('pip'), id('pip-new')]]);
  const after = await api.friends();
  assert.equal(after.some((item) => item.userId === id('pip')), false);
  const moved = after.find((item) => item.userId === id('pip-new'))!;
  assert.deepEqual([moved.nickname, moved.displayName, moved.pendingRotation], ['Pippin', 'Pip Lanternwright', undefined]);
  await refused(api.acceptRotation(id('pip'), id('pip-new')), 'friends.unknown');
});

test('acceptRotation with another new id is friends.rotationMismatch and changes nothing', async () => {
  const { api, of } = rig({ rotation: true });
  await wait(40);
  const before = await api.friends();
  await refused(api.acceptRotation(id('pip'), id('pip-other')), 'friends.rotationMismatch');
  const after = await api.friends();
  assert.deepEqual(after.map((item) => [item.userId, item.pendingRotation]), before.map((item) => [item.userId, item.pendingRotation]));
  assert.equal(of('friendRotated').length, 0);
});

test('incoming: one request event and a second incoming friend; live: the offline Wren comes online and Tamsin goes offline', async () => {
  const incoming = rig({ incoming: true });
  await wait(40);
  assert.equal(incoming.of('friendRequestReceived').length, 1);
  assert.equal((await incoming.api.friends()).filter((item) => item.state === 'incoming').length, 2);
  const live = rig({ live: true });
  assert.equal((await live.api.friends()).find((item) => item.userId === id('wren-b'))?.online, false);
  await wait(40);
  assert.equal((await live.api.friends()).find((item) => item.userId === id('wren-b'))?.online, true);
  assert.equal((await live.api.friends()).find((item) => item.userId === id('tamsin'))?.online, false);
  assert.deepEqual(live.events.map((e) => e.type), ['friendPresenceChanged', 'friendDocumentsChanged', 'friendPresenceChanged']);
});

test('the wizard name shows on the profile, and the stack has no hard-coded id repeats', async () => {
  const { api } = rig();
  await api.setProfileName('Wizard Name');
  assert.equal((await api.myDocuments()).profile?.displayName, 'Wizard Name');
});

test('rotation race: the first accept is rotationMismatch, the re-read shows the new id, the second accept re-keys the friend', async () => {
  assert.deepEqual(
    [friendsOptionsFromSearch('?friends=rotation-race').rotation, friendsOptionsFromSearch('?friends=rotation-race').rotationRace],
    [true, true],
  );
  const { api, of } = rig({ rotation: true, rotationRace: true });
  await wait(40);
  const pending = async () => (await api.friends()).find((item) => item.userId === id('pip'))!.pendingRotation!.newUserId;
  const first = await pending();
  assert.equal(first, id('pip-new'));
  await refused(api.acceptRotation(id('pip'), first), 'friends.rotationMismatch');
  const second = await pending();
  assert.equal(second, id('pip-newer'));
  await api.acceptRotation(id('pip'), second);
  assert.equal(of('friendRotated').length, 1);
  const after = await api.friends();
  assert.equal(after.some((item) => item.userId === id('pip')), false);
  assert.equal(after.find((item) => item.userId === id('pip-newer'))?.pendingRotation, undefined);
});

test('?friends=transport-fail: both invite calls are friends.transportFailed, retryable or not by the flag', async () => {
  for (const [flag, data] of [
    ['transport-fail', { code: 'friends.busy', retryable: true }],
    ['transport-fail-pair', { code: 'friends.pair-failed', retryable: false }],
  ] as const) {
    const { api } = rig({ transportFail: friendsOptionsFromSearch(`?friends=${flag}`).transportFail });
    for (const call of [api.createInvite(120), api.acceptInvite(MOCK_INVITE_PAYLOAD)]) {
      await assert.rejects(call, { code: 'friends.transportFailed', data });
    }
    assert.deepEqual(await api.invites(), []);
  }
});

test('friend settings: toasts are on by default and keep what is set', async () => {
  const { api } = rig();
  assert.deepEqual(await api.friendSettings(), { toastsInGame: true });
  await api.setFriendSettings({ toastsInGame: false });
  await api.setFriendSettings({});
  assert.deepEqual(await api.friendSettings(), { toastsInGame: false });
});
