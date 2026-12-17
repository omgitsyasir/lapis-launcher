import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  approveFailure, isExpired, openRequests, requesterLabel, timeLeftText,
} from '../../src/lib/join-approval.ts';
import { canSendJoinRequest } from '../../src/lib/sync-logic.ts';
import type { JoinRequestSummary } from '../../src/lib/user-identity-types.ts';

const ERRORS: [string, string, string, boolean][] = [
  ['join.codeMismatch', 'first wrong code', "That code doesn't match the one on Steam Deck.", false],
  ['join.cancelled', 'second wrong code', 'This request was cancelled. Start again on Steam Deck.', true],
  ['join.stale', 'used, declined or expired', 'This request has already expired, been used, or been declined.', true],
  ['identity.joinExpired', 'ran out', 'This request expired.', true],
  ['identity.none', 'no identity', 'Set up your identity first.', true],
  ['something.else', 'an unlisted error keeps the engine message', 'engine words', false],
];

for (const [code, name, message, ends] of ERRORS) {
  test(`approve error: ${code} (${name})`, () => {
    assert.deepEqual(approveFailure({ code, message: 'engine words' }, 'Steam Deck'), { message, ends });
  });
}

const request = (expiresAtMs: number): JoinRequestSummary => ({
  requestId: `r${expiresAtMs}`, deviceId: 'd', name: 'Steam Deck', os: 'SteamOS', createdAtMs: 0, expiresAtMs,
});

test('requester label names the device and its system', () => {
  assert.equal(requesterLabel(request(1)), 'Steam Deck (SteamOS)');
  assert.equal(requesterLabel({ name: 'Deck', os: '' }), 'Deck');
});

test('expiry: the countdown, and expired at zero', () => {
  assert.equal(timeLeftText(request(90_000), 0), '1:30');
  assert.equal(timeLeftText(request(1_000), 5_000), '0:00');
  assert.equal(isExpired(request(1_000), 999), false);
  assert.equal(isExpired(request(1_000), 1_000), true);
});

test('open requests drop the expired and sort soonest first', () => {
  const list = [request(9_000), request(500), request(3_000)];
  assert.deepEqual(openRequests(list, 1_000).map((r) => r.expiresAtMs), [3_000, 9_000]);
});

const here = { isThisDevice: true };
const other = { isThisDevice: false };

const SEND: [string, unknown[], { isThisDevice: boolean }[], boolean][] = [
  ['no remotes and no other device', [], [here], false],
  ['nothing at all', [], [], false],
  ['a remote only', [{}], [here], true],
  ['another device only', [], [here, other], true],
  ['both', [{}], [here, other], true],
];

for (const [name, remotes, devices, expected] of SEND) {
  test(`canSendJoinRequest: ${name}`, () => {
    assert.equal(canSendJoinRequest(remotes, devices), expected);
  });
}
