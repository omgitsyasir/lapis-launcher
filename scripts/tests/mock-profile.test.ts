import assert from 'node:assert/strict';
import { test } from 'node:test';
import { codePoints, createMockProfile } from '../../src/lib/adapter/mock-profile.ts';
import { checkAvatar } from '../../src/lib/avatar-check.ts';
import { ACCENT_SWATCHES } from '../../src/lib/styles/accents.ts';
import { avatarPng } from '../../src/lib/styles/avatar-art.ts';
import type { GameEntity } from '../../src/lib/types.ts';

function rig(ready = true) {
  const made = createMockProfile({
    isReady: async () => ready, games: () => [] as GameEntity[], details: () => new Map(), storeIds: async () => [],
  });
  return { ...made };
}

const refused = (call: Promise<unknown>, code: string, paths?: string[]) =>
  assert.rejects(call, (error: { code: string; data?: { paths?: string[] } }) => {
    assert.equal(error.code, code);
    if (paths) assert.deepEqual(error.data?.paths, paths);
    return true;
  });

test('starts as Player, no status, no accent, relay on, device type', async () => {
  const { api } = rig();
  const docs = await api.myDocuments();
  assert.equal(docs.profile?.displayName, 'Player');
  assert.equal(docs.profile?.statusText, '');
  assert.equal(docs.profile?.accent, undefined);
  assert.deepEqual(docs.profile?.relay, { profile: true, stats: true });
  assert.deepEqual(docs.stats.games, []);
  assert.deepEqual(await api.identitySettings(), { deviceVisibility: 'type', relay: { profile: true, stats: true } });
});

test('setProfile validates like the engine and names the field paths', async () => {
  const { api } = rig();
  await refused(api.setProfile({ displayName: '   ' }), 'document.invalid', ['/displayName']);
  await refused(api.setProfile({ displayName: 'x'.repeat(65) }), 'document.invalid', ['/displayName']);
  await refused(api.setProfile({ displayName: 'Ok', statusText: 'y'.repeat(141) }), 'document.invalid', ['/statusText']);
  await refused(api.setProfile({ displayName: 'Ok', accent: 'red' }), 'document.invalid', ['/accent']);
  await refused(api.setProfile({ displayName: '', statusText: 'y'.repeat(141), accent: 'nope' }), 'document.invalid', ['/displayName', '/statusText', '/accent']);
  await api.setProfile({ displayName: ' Ok ', statusText: 'hello', accent: ACCENT_SWATCHES[2]!.hex });
  const profile = (await api.myDocuments()).profile;
  assert.deepEqual([profile?.displayName, profile?.statusText, profile?.accent], ['Ok', 'hello', ACCENT_SWATCHES[2]!.hex]);
});

test('lengths count code points: an emoji is one', async () => {
  const { api } = rig();
  assert.equal(codePoints('😀😀'), 2);
  await api.setProfile({ displayName: '😀'.repeat(64), statusText: '😀'.repeat(140) });
  await refused(api.setProfile({ displayName: '😀'.repeat(65) }), 'document.invalid', ['/displayName']);
  await refused(api.setProfile({ displayName: 'a', statusText: '😀'.repeat(141) }), 'document.invalid', ['/statusText']);
});

test('setAvatar accepts a good PNG, refuses garbage and oversize, and clearAvatar removes it', async () => {
  const { api } = rig();
  const bytes = avatarPng(3);
  const info = await api.setAvatar(bytes);
  assert.deepEqual([info.format, info.width, info.height, info.size], ['png', 64, 64, bytes.length]);
  assert.equal(checkAvatar(await api.avatar(info.hash)).ok, true);
  assert.equal((await api.myDocuments()).profile?.avatar?.hash, info.hash);
  await refused(api.setAvatar(new Uint8Array(100)), 'avatar.invalid');
  await refused(api.setAvatar(new Uint8Array(300_000)), 'avatar.invalid');
  await refused(api.avatar('nope'), 'avatar.unknown');
  await api.clearAvatar();
  assert.equal((await api.myDocuments()).profile?.avatar, undefined);
});

test('identity settings round trip; relay is merged and copied into the profile', async () => {
  const { api } = rig();
  assert.deepEqual(await api.setIdentitySettings({ deviceVisibility: 'hidden' }), { deviceVisibility: 'hidden', relay: { profile: true, stats: true } });
  const stored = await api.setIdentitySettings({ relay: { profile: false, stats: true } });
  assert.deepEqual(stored.relay, { profile: false, stats: true });
  assert.deepEqual((await api.identitySettings()).deviceVisibility, 'hidden');
  assert.deepEqual((await api.myDocuments()).profile?.relay, { profile: false, stats: true });
});

test('every call answers identity.none before the identity is ready', async () => {
  const { api } = rig(false);
  await refused(api.myDocuments(), 'identity.none');
  await refused(api.setProfile({ displayName: 'A' }), 'identity.none');
  await refused(api.setAvatar(avatarPng(1)), 'identity.none');
  await refused(api.clearAvatar(), 'identity.none');
  await refused(api.identitySettings(), 'identity.none');
  await refused(api.setIdentitySettings({ deviceVisibility: 'name' }), 'identity.none');
});

test('setName (the wizard) shows in myDocuments', async () => {
  const { api, setName } = rig();
  setName('  Kit  ');
  assert.equal((await api.myDocuments()).profile?.displayName, 'Kit');
});
