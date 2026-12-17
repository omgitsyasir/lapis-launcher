import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { friendForOffer, planChip, sendableFirst, sendPlan, settingsTarget } from '../../src/lib/friend-send.ts';
import type { FriendDto, FriendState } from '../../src/lib/friends-types.ts';
import type { Friend } from '../../src/lib/p2p-types.ts';

type Transport = { kind: string; id: string };

function friend(userId: string, devices: Transport[][], state: FriendState = 'friend'): FriendDto {
  return {
    userId, fingerprint: userId.slice(0, 4).toUpperCase(), state, online: true, addedAtMs: 0,
    devices: devices.map((transportIds, at) => ({ deviceId: `${userId}-device-${at + 1}`, transportIds })),
  };
}

const p2p = (id: string) => [{ kind: 'p2p', id }];
const daemon = (deviceId: string, state: string, name = ''): Friend =>
  ({ deviceId, name, role: 'restricted', state, transport: null, rttMillis: null });

test('p2p off wins over everything else', () => {
  const plan = sendPlan(friend('a', [p2p('x')]), [daemon('x', 'connected-lan')], false);
  assert.equal(plan.verdict, 'p2p-off');
});

test('ready: exactly one reachable device of two, chosen without asking', () => {
  const plan = sendPlan(friend('a', [p2p('x'), p2p('y')]), [daemon('x', 'disconnected'), daemon('y', 'connected-wan')], true);
  assert.equal(plan.verdict, 'ready');
  assert.deepEqual(plan.reachable.map((device) => device.p2pId), ['y']);
  assert.deepEqual(plan.devices.map((device) => [device.label, device.reach]), [['Unnamed device · x', 'offline'], ['Unnamed device · y', 'direct']]);
});

test('pick: two or more reachable, and relayed counts as reachable', () => {
  const plan = sendPlan(friend('a', [p2p('x'), p2p('y')]), [daemon('x', 'relayed'), daemon('y', 'connected-lan')], true);
  assert.equal(plan.verdict, 'pick');
  assert.deepEqual(plan.reachable.map((device) => device.reach), ['direct', 'relayed']);
  assert.equal(plan.devices[0]?.connection, 'Connected (relay)');
});

test('a relayed single device is ready', () => {
  const plan = sendPlan(friend('a', [p2p('x')]), [daemon('x', 'relayed')], true);
  assert.equal(plan.verdict, 'ready');
  assert.equal(plan.reachable[0]?.reach, 'relayed');
});

test('offline: every known device disconnected', () => {
  const plan = sendPlan(friend('a', [p2p('x'), p2p('y')]), [daemon('x', 'disconnected'), daemon('y', 'disconnected')], true);
  assert.equal(plan.verdict, 'offline');
  assert.equal(plan.reason, null);
});

test('no-path/no-address: the daemon does not hold the id, or there is no p2p id at all', () => {
  const unknown = sendPlan(friend('a', [p2p('x')]), [daemon('other', 'connected-lan')], true);
  assert.deepEqual([unknown.verdict, unknown.reason, unknown.devices[0]?.reach, unknown.devices[0]?.p2pId], ['no-path', 'no-address', 'unknown', null]);
  const bare = sendPlan(friend('a', [[{ kind: 'nostr', id: 'n1' }]]), [], true);
  assert.deepEqual([bare.verdict, bare.reason], ['no-path', 'no-address']);
});

test('no-path/not-connected: known and still dialing', () => {
  const plan = sendPlan(friend('a', [p2p('x')]), [daemon('x', 'dialing')], true);
  assert.deepEqual([plan.verdict, plan.reason, plan.devices[0]?.reach], ['no-path', 'not-connected', 'connecting']);
});

test('no devices at all is no-path with no address', () => {
  const plan = sendPlan(friend('a', []), [daemon('x', 'connected-lan')], true);
  assert.deepEqual([plan.verdict, plan.reason, plan.devices.length], ['no-path', 'no-address', 0]);
});

test('transport kinds other than p2p are ignored', () => {
  const mixed = friend('a', [[{ kind: 'nostr', id: 'x' }, { kind: 'p2p', id: 'y' }]]);
  const plan = sendPlan(mixed, [daemon('x', 'connected-lan'), daemon('y', 'disconnected')], true);
  assert.equal(plan.verdict, 'offline');
  assert.equal(plan.devices[0]?.p2pId, 'y');
});

test('a device with several p2p transports uses the best one', () => {
  const plan = sendPlan(friend('a', [[...p2p('x'), ...p2p('y')]]), [daemon('x', 'relayed'), daemon('y', 'connected-lan')], true);
  assert.equal(plan.verdict, 'ready');
  assert.equal(plan.reachable[0]?.p2pId, 'y');
});

test('labels: Unnamed device · id without a daemon name, a cleaned name with one', () => {
  const plan = sendPlan(
    friend('a', [p2p('x'), p2p('y'), p2p('z')]),
    [daemon('x', 'connected-lan'), daemon('y', 'connected-lan', '\u202eTamsin\u0007 laptop\u2066'), daemon('z', 'connected-lan', '\u202e\u0007')],
    true,
  );
  assert.deepEqual(plan.devices.map((device) => device.label), ['Unnamed device · x', 'Tamsin laptop', 'Unnamed device · z']);
});

test('friendForOffer finds a friend, ignores an unknown id and reports pending and blocked states', () => {
  const list = [
    friend('mate', [p2p('m1')]),
    friend('blocked', [p2p('b1')], 'blocked'),
    friend('pending', [p2p('p1')], 'incoming'),
    friend('twice-blocked', [p2p('m2')], 'blocked'),
    friend('twice', [p2p('m2')]),
  ];
  assert.equal(friendForOffer('m1', list)?.userId, 'mate');
  assert.equal(friendForOffer('nobody', list), null);
  assert.equal(friendForOffer('b1', list)?.state, 'blocked');
  assert.equal(friendForOffer('p1', list)?.state, 'incoming');
  assert.equal(friendForOffer('m2', list)?.userId, 'twice');
  assert.equal(friendForOffer('x', [friend('k', [[{ kind: 'nostr', id: 'x' }]])]), null);
});

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? sources(path) : /\.(ts|svelte)$/.test(name) ? [path] : [];
  });
}

test('nothing accepts for the user: one call of p2pAccept, one of p2pOffers.accept, and no timer near them', () => {
  const files = sources('src/lib').map((path) => [path, readFileSync(path, 'utf8')] as const);
  const calls = (needle: RegExp) => files.filter(([, text]) => needle.test(text)).map(([path]) => path.replace(/\\/g, '/'));
  assert.deepEqual(calls(/api\.p2pAccept\(/), ['src/lib/stores/p2p-offers.svelte.ts']);
  assert.deepEqual(calls(/p2pOffers\.accept\(/), ['src/lib/components/views/IncomingOfferRow.svelte']);
  const row = files.find(([path]) => path.endsWith('IncomingOfferRow.svelte'))?.[1] ?? '';
  assert.match(row, /onclick=\{\(\) => void p2pOffers\.accept\(offer\.offerId\)\}/);
  assert.ok(!/setTimeout|setInterval|\$effect/.test(row));
});

test('a missing address is neutral, not a path problem', () => {
  assert.deepEqual(planChip({ verdict: 'no-path', reason: 'no-address' }), { label: 'No address yet', tone: 'neutral' });
  assert.equal(planChip({ verdict: 'no-path', reason: 'not-connected' }).label, 'No direct path');
  assert.equal(planChip({ verdict: 'offline', reason: null }).label, 'No device connected');
});

test('settingsTarget: p2p off opens P2P, a failed direct path opens Connection, other states open nothing', () => {
  assert.equal(settingsTarget({ verdict: 'p2p-off', reason: null }), 'p2p');
  assert.equal(settingsTarget({ verdict: 'no-path', reason: 'not-connected' }), 'connection');
  assert.equal(settingsTarget({ verdict: 'no-path', reason: 'no-address' }), null);
  for (const verdict of ['ready', 'pick', 'offline'] as const) {
    assert.equal(settingsTarget({ verdict, reason: null }), null);
  }
});

test('friends who can be sent to come first, the rest keep their order', () => {
  const t = (id: string, verdict: 'ready' | 'pick' | 'no-path' | 'offline') => ({ id, plan: { verdict } });
  const ids = sendableFirst([t('a', 'no-path'), t('b', 'ready'), t('c', 'offline'), t('d', 'pick')]).map((x) => x.id);
  assert.deepEqual(ids, ['b', 'd', 'a', 'c']);
});
