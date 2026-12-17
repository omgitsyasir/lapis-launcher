import assert from 'node:assert/strict';
import { test } from 'node:test';
import { tauriFriends } from '../../src/lib/adapter/tauri-friends.ts';
import { documentFieldErrors, friendErrorText } from '../../src/lib/friend-errors.ts';
import { TOASTS_IN_GAME_KEY, toastsChange, toastsInGame } from '../../src/lib/friend-settings.ts';

test('every method of the live friends and profile adapter rejects identity.unavailable', async () => {
  const methods = Object.values(tauriFriends) as (() => Promise<unknown>)[];
  assert.equal(methods.length, 20);
  for (const call of methods) {
    await assert.rejects(call(), (error: { code: string }) => error.code === 'identity.unavailable');
  }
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
