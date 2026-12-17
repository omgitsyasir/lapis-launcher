import assert from 'node:assert/strict';
import { test } from 'node:test';
import { gateBeta12 } from '../../src/lib/core-gate.ts';
import { parseSteamId64, planSteamChange, randomAccountId, saveLocalSteamId } from '../../src/lib/store-id-change.ts';
import type { MigrationApi } from '../../src/lib/store-id-migration.ts';
import type { MigrationPlan } from '../../src/lib/store-id-migration-types.ts';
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

const plan: MigrationPlan = {
  namespace: 'steam', old: '7', new: '8', games: [{ gameId: 'a', directories: [{ from: 'x', to: 'y' }] }], embedded: [],
};

function fake(current: string | null, local: string | null, planned: MigrationPlan) {
  const asked: string[][] = [];
  const api = {
    storeIds: async () => ({
      storeIds: current ? [{ namespace: 'steam', id: current }] : [],
      storeIdentities: [],
    }),
    getIdentity: async () => {
      if (!local) throw new Error('none');
      return { accountName: 'A', steamId64: steamId64FromAccountId(Number(local)), language: 'english', generated: false };
    },
    planStoreIdMigration: async (_ns: string, oldId: string, newId: string) => (asked.push([oldId, newId]), planned),
  } as unknown as MigrationApi;
  return { api, asked };
}

test('planSteamChange: invalid, same, apply (nothing to move or no old id), pending', async () => {
  const bad = await planSteamChange(fake('7', '7', plan).api, 'abc');
  assert.equal(bad.kind, 'invalid');
  assert.ok(bad.kind === 'invalid' && bad.message.length > 0);
  assert.deepEqual(await planSteamChange(fake('7', '7', plan).api, steamId64FromAccountId(7)), { kind: 'same' });
  const none = fake('7', '7', { ...plan, games: [] });
  const apply = await planSteamChange(none.api, steamId64FromAccountId(8));
  assert.deepEqual(apply, { kind: 'apply', user: { accountId: '8', steamId64: steamId64FromAccountId(8) } });
  assert.deepEqual(none.asked, [['7', '8']]);
  assert.equal((await planSteamChange(fake(null, null, plan).api, steamId64FromAccountId(8))).kind, 'apply');
  const pending = fake(null, '7', plan);
  const result = await planSteamChange(pending.api, steamId64FromAccountId(8));
  assert.equal(result.kind, 'pending');
  assert.deepEqual(pending.asked, [['7', '8']]);
});

test('needsCore falls back to a plain local Steam ID change', async () => {
  const saved: unknown[] = [];
  const full = {
    ...fake('7', '7', plan).api,
    setIdentity: async (next: unknown) => void saved.push(next),
  } as unknown as MigrationApi;
  const api = gateBeta12(full);
  assert.deepEqual(await planSteamChange(api, steamId64FromAccountId(7)), { kind: 'same' });
  const planned = await planSteamChange(api, steamId64FromAccountId(8));
  assert.ok(planned.kind === 'local');
  assert.deepEqual(planned.user, { accountId: '8', steamId64: steamId64FromAccountId(8) });
  await saveLocalSteamId(api, planned.user);
  assert.deepEqual(saved, [{ accountName: 'A', steamId64: steamId64FromAccountId(8), language: 'english', generated: false }]);
});
