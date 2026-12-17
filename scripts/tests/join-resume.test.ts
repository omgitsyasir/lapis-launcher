// The join markers against an in-memory storage: nothing here needs a window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  PENDING_KEY, SETTLING_KEY, clearSettling, forgetJoin, isSettling, joinArrived, pendingJoin, rememberJoin, resumeJoin,
  type JoinStorage,
} from '../../src/lib/join-resume.ts';
import type { IdentityState, JoinRequest } from '../../src/lib/user-identity-types.ts';

function memory() {
  const values = new Map<string, string>();
  const storage: JoinStorage = {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
    removeItem: (key) => void values.delete(key),
  };
  return { storage, values };
}

const request: JoinRequest = {
  requestId: 'join-1', deviceId: 'd', joinKey: 'JOINKEY', code: 'K7QMZ-3XR5T', name: 'PC', os: 'Windows',
  createdAtMs: 1_000, expiresAtMs: 2_000,
};

function engine(state: 'none' | 'ready') {
  const asked: string[] = [];
  const answer = (state === 'ready' ? { state, userId: 'u1' } : { state }) as IdentityState;
  return { asked, api: { completeJoin: async (id: string) => (asked.push(id), answer) } };
}

test('a pending join survives a restart without its code', async () => {
  const { storage, values } = memory();
  rememberJoin(storage, request);
  assert.doesNotMatch([...values.values()].join(), /K7QMZ|JOINKEY/);
  const after = engine('ready');
  const resumed = await resumeJoin(after.api, storage, 1_500);
  assert.equal(resumed.kind, 'ready');
  assert.deepEqual(after.asked, ['join-1']);
  assert.equal(pendingJoin(storage), null);
  assert.ok(isSettling(storage, 'u1'));
});

test('an expired pending join is dropped', async () => {
  const { storage, values } = memory();
  rememberJoin(storage, request);
  const after = engine('ready');
  assert.deepEqual(await resumeJoin(after.api, storage, 2_000), { kind: 'lost' });
  assert.deepEqual(after.asked, []);
  assert.equal(values.size, 0);
});

test('no grant yet, or a refusal, also drops it: the code is gone', async () => {
  const { storage, values } = memory();
  rememberJoin(storage, request);
  assert.deepEqual(await resumeJoin(engine('none').api, storage, 1_500), { kind: 'lost' });
  rememberJoin(storage, request);
  const stale = { completeJoin: async () => Promise.reject({ code: 'join.stale' }) };
  assert.deepEqual(await resumeJoin(stale, storage, 1_500), { kind: 'lost' });
  assert.equal(values.size, 0);
  assert.deepEqual(await resumeJoin(stale, storage, 1_500), { kind: 'idle' });
});

test('joining is derived from the settling marker for this user only', () => {
  const { storage } = memory();
  assert.equal(isSettling(storage, 'u1'), false);
  rememberJoin(storage, request);
  joinArrived(storage, 'u1');
  assert.equal(pendingJoin(storage), null);
  assert.equal(isSettling(storage, 'u1'), true);
  assert.equal(isSettling(storage, 'u2'), false);
  clearSettling(storage);
  assert.equal(isSettling(storage, 'u1'), false);
});

test('only requestId and expiresAtMs are stored', () => {
  const { storage, values } = memory();
  rememberJoin(storage, request);
  assert.deepEqual([...values.keys()], [PENDING_KEY]);
  assert.deepEqual(JSON.parse(values.get(PENDING_KEY)!), { requestId: 'join-1', expiresAtMs: 2_000 });
  joinArrived(storage, 'u1');
  assert.deepEqual(JSON.parse(values.get(SETTLING_KEY)!), { userId: 'u1' });
  forgetJoin(storage);
});

test('a storage that throws, or holds junk, is read as nothing', () => {
  const broken = () => {
    throw new Error('denied');
  };
  const storage: JoinStorage = { getItem: broken, setItem: broken, removeItem: broken };
  rememberJoin(storage, request);
  joinArrived(storage, 'u1');
  assert.equal(pendingJoin(storage), null);
  const junk = memory();
  junk.values.set(PENDING_KEY, '{"requestId":3}');
  junk.values.set(SETTLING_KEY, 'not json');
  assert.equal(pendingJoin(junk.storage), null);
  assert.equal(isSettling(junk.storage, 'u1'), false);
});
