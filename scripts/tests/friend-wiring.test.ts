import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { tauriFriends } from '../../src/lib/adapter/tauri-friends.ts';
import { tauriProfile } from '../../src/lib/adapter/tauri-profile.ts';
import { BETA12_ONLY } from '../../src/lib/core-gate.ts';
import { documentFieldErrors, friendErrorText } from '../../src/lib/friend-errors.ts';
import { TOASTS_IN_GAME_KEY, toastsChange, toastsInGame } from '../../src/lib/friend-settings.ts';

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

test('acceptRotation sends the old and the new id', async () => {
  await tauriFriends.acceptRotation('old', 'new');
  assert.deepEqual(calls, [['accept_rotation', { oldUserId: 'old', newUserId: 'new' }]]);
});

test('beta.12 friend calls reject lapis.needsCore without invoking', async () => {
  const live = tauriFriends as unknown as Record<string, () => Promise<unknown>>;
  const gated = BETA12_ONLY.filter((name) => name in live);
  assert.equal(gated.length, 11);
  for (const name of gated) {
    await assert.rejects(live[name]!(), (error: { code: string }) => error.code === 'lapis.needsCore', name);
  }
  assert.deepEqual(calls, []);
});

test('friendErrorText: friendly wording, the engine message for the rest', () => {
  assert.equal(
    friendErrorText({ code: 'friends.noTransport', message: 'x' }),
    'Friends cannot reach each other until the friends extension is installed and running.',
  );
  for (const code of [
    'friends.unknown', 'friends.blocked', 'invite.expired', 'invite.used', 'invite.invalid', 'friends.tooLarge',
    'identity.none', 'identity.revoked', 'identity.keychain', 'document.invalid', 'document.tooLarge',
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

test('the in-game toast switch is on unless exactly false', () => {
  assert.equal(TOASTS_IN_GAME_KEY, 'friends.toastsInGame');
  assert.equal(toastsInGame({}), true);
  assert.equal(toastsInGame({ [TOASTS_IN_GAME_KEY]: true }), true);
  assert.equal(toastsInGame({ [TOASTS_IN_GAME_KEY]: false }), false);
  assert.equal(toastsInGame({ [TOASTS_IN_GAME_KEY]: 0 }), true);
  assert.deepEqual(toastsChange(false), { 'friends.toastsInGame': false });
});
