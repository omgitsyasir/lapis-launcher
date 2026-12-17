import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { tauriFriends } from '../../src/lib/adapter/tauri-friends.ts';
import { tauriProfile } from '../../src/lib/adapter/tauri-profile.ts';
import { documentFieldErrors, friendErrorText } from '../../src/lib/friend-errors.ts';

const calls: [string, unknown][] = [];
const answers = new Map<string, unknown>();
Object.assign(globalThis, {
  window: {
    __TAURI_INTERNALS__: {
      invoke: async (command: string, args: unknown) => {
        calls.push([command, args]);
        return answers.get(command);
      },
    },
  },
});

beforeEach(() => {
  calls.length = 0;
  answers.clear();
});

test('profile and document calls invoke their commands', async () => {
  answers.set('my_documents', { stats: { games: [] } });
  answers.set('avatar', new ArrayBuffer(0));
  answers.set('friend_documents', { viaRelay: false });
  await tauriProfile.myDocuments();
  await tauriProfile.setProfile({ displayName: 'Sam' });
  await tauriProfile.setAvatar(new Uint8Array([1, 2]));
  await tauriProfile.clearAvatar();
  await tauriProfile.avatar('h');
  await tauriProfile.identitySettings();
  await tauriProfile.setIdentitySettings({ deviceVisibility: 'hidden' });
  await tauriFriends.friendDocuments('u');
  assert.deepEqual(calls, [
    ['my_documents', {}],
    ['set_profile', { input: { displayName: 'Sam' } }],
    ['set_avatar', { bytes: [1, 2] }],
    ['clear_avatar', {}],
    ['avatar', { hash: 'h' }],
    ['identity_settings', {}],
    ['set_identity_settings', { input: { deviceVisibility: 'hidden' } }],
    ['friend_documents', { userId: 'u' }],
  ]);
});

test('avatar returns a Uint8Array from the raw response', async () => {
  answers.set('avatar', new Uint8Array([137, 80, 78, 71]).buffer);
  const bytes = await tauriProfile.avatar('h');
  assert.ok(bytes instanceof Uint8Array);
  assert.deepEqual([...bytes], [137, 80, 78, 71]);
});

test('myDocuments and friendDocuments drop null fields', async () => {
  const stats = { version: 'v', games: [], recent: [] };
  answers.set('my_documents', { profile: null, presence: null, stats, publishedAtMs: null });
  assert.deepEqual(await tauriProfile.myDocuments(), { stats });
  answers.set('friend_documents', {
    profile: { displayName: 'Pip', avatar: null, accent: null },
    presence: { game: null, devices: null, lastSeenMs: 0 },
    stats: null,
    updatedAtMs: null,
    viaRelay: false,
  });
  assert.deepEqual(await tauriFriends.friendDocuments('u'), {
    profile: { displayName: 'Pip' }, presence: { lastSeenMs: 0 }, viaRelay: false,
  });
});

test("friendDocuments maps core's friend profile, presence and stats (nulls dropped)", async () => {
  const stats = { version: '7', issuedAtMs: 1, totalSeconds: 60, games: [], recent: [], receivedAtMs: 9 };
  answers.set('friend_documents', {
    profile: {
      version: '5', issuedAtMs: 1, displayName: 'Pip', statusText: '', avatarHash: 'abc', accent: null,
      storeIds: [], receivedAtMs: 9,
    },
    presence: { state: null, game: null, lastSeenMs: 3, devices: [{ type: 'desktop', name: null, state: 'online' }], receivedAtMs: 9 },
    stats,
    updatedAtMs: 9,
    viaRelay: true,
  });
  assert.deepEqual(await tauriFriends.friendDocuments('u'), {
    profile: { version: '5', issuedAtMs: 1, displayName: 'Pip', statusText: '', avatarHash: 'abc', storeIds: [], receivedAtMs: 9 },
    presence: { lastSeenMs: 3, devices: [{ type: 'desktop', state: 'online' }], receivedAtMs: 9 },
    stats,
    updatedAtMs: 9,
    viaRelay: true,
  });
});

test('every beta.12 friend call invokes its command', async () => {
  await tauriFriends.friends();
  await tauriFriends.createInvite(3600);
  await tauriFriends.invites();
  await tauriFriends.cancelInvite('i');
  await tauriFriends.acceptInvite('code');
  await tauriFriends.acceptFriend('u');
  await tauriFriends.removeFriend('u');
  await tauriFriends.blockFriend('u');
  await tauriFriends.unblockFriend('u');
  await tauriFriends.setFriendNickname('u', null);
  await tauriFriends.friendSettings();
  await tauriFriends.setFriendSettings({ toastsInGame: false });
  assert.deepEqual(calls, [
    ['friends', {}],
    ['create_invite', { ttlSeconds: 3600 }],
    ['invites', {}],
    ['cancel_invite', { inviteId: 'i' }],
    ['accept_invite', { invite: 'code' }],
    ['accept_friend', { userId: 'u' }],
    ['remove_friend', { userId: 'u' }],
    ['block_friend', { userId: 'u' }],
    ['unblock_friend', { userId: 'u' }],
    ['set_friend_nickname', { userId: 'u', nickname: null }],
    ['friend_settings', {}],
    ['set_friend_settings', { input: { toastsInGame: false } }],
  ]);
});

test('store id collisions stay refused without invoking', async () => {
  await assert.rejects(tauriFriends.storeIdCollisions(), { code: 'lapis.needsCore' });
  assert.deepEqual(calls, []);
});

test('identity.keyMissing has a plain message', () => {
  assert.match(friendErrorText({ code: 'identity.keyMissing', message: 'raw' }), /key .* missing/);
});

test('friendErrorText: friendly wording, the engine message for the rest', () => {
  assert.equal(
    friendErrorText({ code: 'friends.noTransport', message: 'x' }),
    'Friends cannot reach each other until the friends extension is installed and running.',
  );
  for (const code of [
    'friends.unknown', 'friends.blocked', 'invite.expired', 'invite.used', 'invite.invalid', 'friends.tooLarge',
    'identity.none', 'identity.keychain', 'document.invalid', 'document.tooLarge',
    'document.badSignature', 'document.stale', 'avatar.invalid', 'avatar.tooLarge', 'identity.unavailable',
  ]) {
    assert.notEqual(friendErrorText({ code, message: 'engine words' }), 'engine words', code);
  }
  assert.equal(friendErrorText({ code: 'something.else', message: 'engine words' }), 'engine words');
  assert.equal(friendErrorText({ code: 'avatar.unreadable', message: 'notes.txt is not an image.' }), 'notes.txt is not an image.');
});

test('documentFieldErrors maps data.paths to messages and ignores the rest', () => {
  const found = documentFieldErrors({ code: 'document.invalid', data: { paths: ['/displayName', '/accent', '/other', 4] } });
  assert.deepEqual(Object.keys(found), ['/displayName', '/accent']);
  assert.deepEqual(documentFieldErrors({ code: 'document.invalid' }), {});
  assert.deepEqual(documentFieldErrors({ code: 'x', data: { paths: 'no' } }), {});
});
