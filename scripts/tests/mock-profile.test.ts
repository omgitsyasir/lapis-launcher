import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { createMockFriendSettings } from '../../src/lib/adapter/mock-friend-settings.ts';
import { codePoints, createMockProfile } from '../../src/lib/adapter/mock-profile.ts';
import { checkAvatar } from '../../src/lib/avatar-check.ts';
import { gateBeta12 } from '../../src/lib/core-gate.ts';
import { createToastsSwitch, readToastsInGame, writeToastsInGame, type ToastsTarget } from '../../src/lib/friend-settings.ts';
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

test('toastsInGame is read and written through friend settings, not host settings', async () => {
  const calls: string[] = [];
  const settings = createMockFriendSettings();
  const api = {
    friendSettings: () => (calls.push('friendSettings'), settings.friendSettings()),
    setFriendSettings: (changes: { toastsInGame?: boolean }) => (calls.push('setFriendSettings'), settings.setFriendSettings(changes)),
  };
  assert.equal(await readToastsInGame(api), true);
  await writeToastsInGame(api, false);
  assert.equal(await readToastsInGame(api), false);
  assert.deepEqual(calls, ['friendSettings', 'setFriendSettings', 'friendSettings']);
  // The store (runes, so not importable here) goes through the switch and never the host store.
  const store = readFileSync(new URL('../../src/lib/stores/profile.svelte.ts', import.meta.url), 'utf8');
  assert.ok(store.includes('createToastsSwitch(api, this,') && store.includes('#toasts.read()') && store.includes('#toasts.write(on)'));
  assert.ok(!/hostSettings|setHostSettings|hostChanged/i.test(store));
});

test('needsCore hides the setting and the profile still loads', async () => {
  const { api } = rig();
  const gated = gateBeta12({ ...api, ...createMockFriendSettings() });
  assert.equal(await readToastsInGame(gated), null);
  assert.equal((await gated.myDocuments()).profile?.displayName, 'Player');
  assert.equal((await gated.identitySettings()).deviceVisibility, 'type');
  // Any other failure is not read as "no setting".
  await assert.rejects(
    readToastsInGame({ friendSettings: () => Promise.reject({ code: 'identity.none', message: 'x' }) }),
    { code: 'identity.none' },
  );
});

const toasts = () => ({ toastsInGame: true, toastsError: null }) as ToastsTarget;
const asError = (caught: unknown) => caught as { code: string; message: string };

test('a late toasts read does not undo the flip', async () => {
  const answers: ((value: { toastsInGame: boolean }) => void)[] = [];
  let written = () => {};
  const target = toasts();
  const toggle = createToastsSwitch(
    {
      friendSettings: () => new Promise((resolve) => answers.push(resolve)),
      setFriendSettings: () => new Promise<void>((resolve) => (written = resolve)),
    },
    target,
    asError,
  );
  const before = toggle.read();
  const write = toggle.write(false);
  const during = toggle.read();
  answers[1]!({ toastsInGame: true });
  await during;
  written();
  await write;
  answers[0]!({ toastsInGame: true });
  await before;
  assert.equal(target.toastsInGame, false);
});

test('a failed toasts read keeps the section and its error; needsCore alone hides it', async () => {
  let code = 'engine.unavailable';
  const target: ToastsTarget = { toastsInGame: null, toastsError: null };
  const toggle = createToastsSwitch(
    { friendSettings: () => Promise.reject({ code, message: 'x' }), setFriendSettings: async () => {} },
    target,
    asError,
  );
  await toggle.read();
  assert.deepEqual([target.toastsInGame, target.toastsError?.code], [null, 'engine.unavailable']);
  target.toastsInGame = false;
  await toggle.read();
  assert.equal(target.toastsInGame, false);
  code = 'lapis.needsCore';
  await toggle.read();
  assert.deepEqual([target.toastsInGame, target.toastsError], [null, null]);
  const section = readFileSync('src/lib/components/settings/identity/PrivacySection.svelte', 'utf8');
  assert.match(section, /toastsInGame !== null \|\| profile\.toastsError/);
  assert.match(section, /friendErrorText\(profile\.toastsError\)/);
});
