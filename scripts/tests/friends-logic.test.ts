import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { friendsAvailability } from '../../src/lib/friends-availability.ts';
import { isDeviceCodeError, onlyFriends, withoutIdentityPeers } from '../../src/lib/friends-logic.ts';
import type { Friend } from '../../src/lib/p2p-types.ts';

const peer = (deviceId: string, role: Friend['role']): Friend => ({
  deviceId, name: deviceId, role, state: 'disconnected', transport: null, rttMillis: null,
});

test('only restricted peers are friends', () => {
  const shown = onlyFriends([peer('a', 'restricted'), peer('b', 'full'), peer('c', 'admin')], []);
  assert.deepEqual(shown.map((item) => item.deviceId), ['a']);
});

test('an unfinished device link is not a friend', () => {
  const shown = onlyFriends(
    [peer('a', 'restricted'), peer('b', 'restricted')],
    [{ deviceId: 'b', linking: true }, { deviceId: 'a', linking: false }],
  );
  assert.deepEqual(shown.map((item) => item.deviceId), ['a']);
});

test('only the device-code refusal offers the way to Devices & sync', () => {
  assert.equal(isDeviceCodeError({ code: 'p2p.deviceCode' }), true);
  assert.equal(isDeviceCodeError({ code: 'p2p.wrong-code' }), false);
  assert.equal(isDeviceCodeError(null), false);
});

test('a friend\'s transport peer is absent from the old peer list', () => {
  const identityFriend = {
    devices: [{ deviceId: 'd1', transportIds: [{ kind: 'p2p', id: 'a' }, { kind: 'nostr', id: 'b' }], direct: true }],
  };
  const shown = withoutIdentityPeers([peer('a', 'restricted'), peer('b', 'restricted')], [identityFriend]);
  assert.deepEqual(shown.map((item) => item.deviceId), ['b']);
  const list = readFileSync('src/lib/components/views/FriendList.svelte', 'utf8');
  assert.match(list, /withoutIdentityPeers\(onlyFriends\(p2p\.friends, sync\.paired\), identityFriends\.list\)/);
});

test('a needsCore friends() leaves the old peer list unchanged', () => {
  assert.equal(friendsAvailability({ code: 'lapis.needsCore' }), 'later');
  // The store holds no friends then.
  const store = readFileSync('src/lib/stores/friends.svelte.ts', 'utf8');
  assert.match(store, /if \(this\.availability === 'later'\) \{\s*this\.list = \[\];/);
  const peers = [peer('a', 'restricted'), peer('b', 'restricted')];
  assert.deepEqual(withoutIdentityPeers(peers, []), peers);
});
