import assert from 'node:assert/strict';
import { test } from 'node:test';
import { changeSteamId, parseSteamId64, randomAccountId } from '../../src/lib/store-id-change.ts';
import { steamId64FromAccountId } from '../../src/lib/store-id.ts';

test('parseSteamId64: 17 digits of an individual account', () => {
  assert.deepEqual(parseSteamId64(` ${steamId64FromAccountId(1234)} `), { accountId: 1234, steamId64: steamId64FromAccountId(1234) });
  for (const bad of ['', '7656119796026572', '765611979602657280', '7656119796026572a', '76561197960265728', '76561202255233024']) {
    assert.ok('error' in parseSteamId64(bad), bad);
  }
  assert.ok('accountId' in parseSteamId64('76561202255233023'));
});

test('randomAccountId: never 0, never an avoided id, from the injected rng', () => {
  const draws = [0, 0.5, 0.25, 0.999999];
  let at = 0;
  const id = randomAccountId(new Set([String(Math.floor(0.5 * 2 ** 32))]), () => draws[at++]!);
  assert.equal(id, Math.floor(0.25 * 2 ** 32));
  assert.equal(at, 3);
  assert.ok(randomAccountId(new Set()) > 0);
});

test('changeSteamId applies the new id, name and language kept, and refuses a bad one', async () => {
  const saved: unknown[] = [];
  const current = { accountName: 'A', steamId64: steamId64FromAccountId(7), language: 'french', generated: true };
  const api = {
    getIdentity: async () => ({ ...current }),
    setIdentity: async (next: typeof current) => (saved.push(next), next),
  };
  assert.equal((await changeSteamId(api, 'abc')).kind, 'invalid');
  assert.deepEqual(saved, []);
  assert.deepEqual(await changeSteamId(api, steamId64FromAccountId(8)), { kind: 'applied' });
  assert.deepEqual(saved, [{ ...current, steamId64: steamId64FromAccountId(8), generated: false }]);
});
