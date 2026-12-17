import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockJoinApproval } from '../../src/lib/adapter/mock-join-approval.ts';
import type { EngineEvent } from '../../src/lib/types.ts';

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const fails = (promise: Promise<unknown>) =>
  promise.then(() => null, (error: { code: string; data?: unknown }) => error);

function rig(options: { ready?: boolean; lifetimeMs?: number; incomingMs?: number | null } = {}) {
  const events: EngineEvent[] = [];
  let ready = options.ready ?? true;
  const made = createMockJoinApproval({
    emit: (event) => void events.push(event),
    isReady: () => ready,
    incomingMs: options.incomingMs === undefined ? 5 : options.incomingMs,
    lifetimeMs: options.lifetimeMs ?? 1_000,
  });
  return { ...made, events, setReady: (value: boolean) => (ready = value) };
}

test('a request from the Steam Deck arrives once, without a code', async () => {
  const { api, events, dispose } = rig();
  await wait(30);
  assert.equal(events.length, 1);
  assert.deepEqual(events[0], {
    type: 'joinRequested', requestId: (events[0] as { requestId: string }).requestId,
    deviceId: (events[0] as { deviceId: string }).deviceId, name: 'Steam Deck', os: 'SteamOS',
  });
  const [open] = await api.joinRequests();
  assert.equal(open?.name, 'Steam Deck');
  assert.ok(open && open.expiresAtMs - open.createdAtMs === 1_000);
  assert.ok(!JSON.stringify(open).includes('K7QMZ'));
  dispose();
});

test('nothing arrives while the identity is not ready, or when none was asked for', async () => {
  const none = rig({ ready: false });
  const off = rig({ incomingMs: null });
  await wait(30);
  assert.equal(none.events.length, 0);
  assert.equal(off.events.length, 0);
  assert.deepEqual(await none.api.joinRequests(), []);
});

test('the right code approves: any case, spaces and dashes', async () => {
  const { api } = rig();
  await wait(30);
  const [open] = await api.joinRequests();
  await api.approveJoin(open!.requestId, ' k7qmz 3xr5t ');
  assert.deepEqual(await api.joinRequests(), []);
  assert.equal((await fails(api.approveJoin(open!.requestId, 'K7QMZ3XR5T')))?.code, 'join.stale');
});

test('a wrong code is join.codeMismatch, the second cancels with join.cancelled, then join.stale', async () => {
  const { api } = rig();
  await wait(30);
  const [open] = await api.joinRequests();
  const id = open!.requestId;
  assert.equal((await fails(api.approveJoin(id, 'AAAAA-AAAAA')))?.code, 'join.codeMismatch');
  assert.equal((await api.joinRequests()).length, 1);
  const second = await fails(api.approveJoin(id, 'BBBBB-BBBBB'));
  assert.equal(second?.code, 'join.cancelled');
  assert.deepEqual(second?.data, { reason: 'codeMismatch' });
  assert.deepEqual(await api.joinRequests(), []);
  assert.equal((await fails(api.approveJoin(id, 'K7QMZ-3XR5T')))?.code, 'join.stale');
});

test('the right code still works on the second try', async () => {
  const { api } = rig();
  await wait(30);
  const [open] = await api.joinRequests();
  await fails(api.approveJoin(open!.requestId, 'AAAAA-AAAAA'));
  await api.approveJoin(open!.requestId, 'K7QMZ-3XR5T');
  assert.deepEqual(await api.joinRequests(), []);
});

test('reject removes the request; an unknown id is join.stale', async () => {
  const { api } = rig();
  await wait(30);
  const [open] = await api.joinRequests();
  await api.rejectJoin(open!.requestId);
  assert.deepEqual(await api.joinRequests(), []);
  assert.equal((await fails(api.approveJoin('nope', 'K7QMZ-3XR5T')))?.code, 'join.stale');
});

test('past expiry the request is gone from the list and approving says identity.joinExpired', async () => {
  const { api } = rig({ lifetimeMs: 40 });
  await wait(20);
  const [open] = await api.joinRequests();
  await wait(60);
  assert.deepEqual(await api.joinRequests(), []);
  assert.equal((await fails(api.approveJoin(open!.requestId, 'K7QMZ-3XR5T')))?.code, 'identity.joinExpired');
});

test('approving without an identity is identity.none', async () => {
  const { api, setReady } = rig();
  await wait(30);
  const [open] = await api.joinRequests();
  setReady(false);
  assert.equal((await fails(api.approveJoin(open!.requestId, 'K7QMZ-3XR5T')))?.code, 'identity.none');
});
