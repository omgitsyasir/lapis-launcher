import assert from 'node:assert/strict';
import { test } from 'node:test';
import { isDeviceCodeError, onlyFriends } from '../../src/lib/friends-logic.ts';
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
