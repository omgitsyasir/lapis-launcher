import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { friendForOffer, sendableFirst, sendPlan, settingsTarget, VERDICT_CHIP } from '../../src/lib/friend-send.ts';
import type { FriendDto, FriendState } from '../../src/lib/friends-types.ts';
import type { Friend } from '../../src/lib/p2p-types.ts';

type Transport = { kind: string; id: string };

function friend(userId: string, devices: Transport[][], state: FriendState = 'friend', direct: boolean[] = []): FriendDto {
  return {
    userId, fingerprint: userId.slice(0, 4).toUpperCase(), state, online: true, addedAtMs: 0,
    devices: devices.map((transportIds, at) => ({ deviceId: `${userId}-device-${at + 1}`, transportIds, direct: direct[at] ?? true })),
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

test('ready: two reachable takes the best, and relayed counts as reachable', () => {
  const plan = sendPlan(friend('a', [p2p('x'), p2p('y')]), [daemon('x', 'relayed'), daemon('y', 'connected-lan')], true);
  assert.equal(plan.verdict, 'ready');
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

test('no device of the friend is a peer here: elsewhere, no settings link', () => {
  const cases = [
    friend('a', [p2p('x')]),
    friend('a', [p2p('x')], 'friend', [false]),
    friend('a', [[{ kind: 'nostr', id: 'other' }]]),
    friend('a', []),
  ];
  for (const who of cases) {
    const plan = sendPlan(who, [daemon('other', 'connected-lan')], true);
    assert.deepEqual([plan.verdict, plan.reason, plan.devices.length], ['elsewhere', null, 0]);
    assert.equal(settingsTarget(plan), null);
    assert.equal(VERDICT_CHIP[plan.verdict].label, 'Not connected yet');
  }
});

test('only direct devices are offered', () => {
  const peers = [daemon('x', 'connected-lan'), daemon('y', 'connected-lan')];
  const plan = sendPlan(friend('a', [p2p('x'), p2p('y')], 'friend', [false, true]), peers, true);
  assert.equal(plan.verdict, 'ready');
  assert.deepEqual(plan.devices.map((device) => device.p2pId), ['y']);
  assert.deepEqual(plan.reachable.map((device) => device.p2pId), ['y']);
});

test('a peer here that is not direct yet: offline', () => {
  for (const state of ['connected-lan', 'dialing', 'disconnected']) {
    const plan = sendPlan(friend('a', [p2p('x')], 'friend', [false]), [daemon('x', state)], true);
    assert.deepEqual([plan.verdict, plan.reason, plan.devices.length], ['offline', null, 0]);
    assert.equal(settingsTarget(plan), null);
  }
  // A direct device that is merely disconnected does not turn a not-yet-direct one into a path problem.
  const mixed = sendPlan(friend('a', [p2p('x'), p2p('y')], 'friend', [true, false]), [daemon('x', 'disconnected'), daemon('y', 'dialing')], true);
  assert.equal(mixed.verdict, 'offline');
});

test('a direct device without a path: not-connected with the Connection link', () => {
  const plan = sendPlan(friend('a', [p2p('x')]), [daemon('x', 'dialing')], true);
  assert.deepEqual([plan.verdict, plan.reason, plan.devices[0]?.reach], ['no-path', 'not-connected', 'connecting']);
  assert.equal(settingsTarget(plan), 'connection');
  assert.equal(VERDICT_CHIP[plan.verdict].label, 'No direct path');
});

test('p2p off still opens Settings > P2P', () => {
  const plan = sendPlan(friend('a', []), [], false);
  assert.equal(plan.verdict, 'p2p-off');
  assert.equal(settingsTarget(plan), 'p2p');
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

test('settingsTarget: the states without a fix in Settings open nothing', () => {
  for (const verdict of ['ready', 'offline', 'elsewhere'] as const) {
    assert.equal(settingsTarget({ verdict, reason: null }), null);
  }
  assert.equal(VERDICT_CHIP.offline.label, 'Not connected');
});

test('friends who can be sent to come first, the rest keep their order', () => {
  const t = (id: string, verdict: 'ready' | 'no-path' | 'offline') => ({ id, plan: { verdict } });
  const ids = sendableFirst([t('a', 'no-path'), t('b', 'ready'), t('c', 'offline'), t('d', 'ready')]).map((x) => x.id);
  assert.deepEqual(ids, ['b', 'd', 'a', 'c']);
});

test('a friend has one device: no send copy points at another PC of yours and nothing asks which device', () => {
  const read = (path: string) => readFileSync(`src/lib/${path}`, 'utf8');
  const notReady = read('components/friends/SendNotReady.svelte');
  assert.match(notReady, /No direct connection to \$\{name\} yet\. Ask them to open Lapis, then try again\./);
  assert.ok(!/from the PC|another PC|your other/i.test(notReady + read('friend-send.ts')));
  for (const file of ['SendDeviceLine', 'SendFriendPicker', 'SendGameDialog']) {
    assert.ok(!/type="radio"|chosen\[/.test(read(`components/friends/${file}.svelte`)), file);
  }
});
