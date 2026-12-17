import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  adoptStoreId, applyProgress, applyReport, beginAttempt, compareStoreIds, decideStoreId, embeddedWarning, emptyRun,
  failedText, gameRunningText, localAccountId, migrationRows, overallProgress, reconcileStoreId, runMigration, userSteam,
  type MigrationApi,
} from '../../src/lib/store-id-migration.ts';
import type { MigrationPlan, MigrationReport } from '../../src/lib/store-id-migration-types.ts';
import { gateBeta12 } from '../../src/lib/core-gate.ts';
import { steamId64FromAccountId } from '../../src/lib/store-id.ts';
import type { UserStoreIds } from '../../src/lib/user-identity-types.ts';

const user = (id: string): UserStoreIds => ({
  storeIds: [{ namespace: 'steam', id }],
  storeIdentities: [{ platform: 'steam', userId: steamId64FromAccountId(Number(id)), accountId: id }],
});

test('local account id: the low 32 bits of the emulator Steam id, null when there is none', () => {
  assert.equal(localAccountId({ steamId64: steamId64FromAccountId(1234) }), '1234');
  assert.equal(localAccountId({ steamId64: 'not a number' }), null);
  assert.equal(localAccountId(null), null);
});

test('user steam: the synced entry, the Steam id 64 derived when the identity is missing', () => {
  assert.deepEqual(userSteam(user('42')), { accountId: '42', steamId64: steamId64FromAccountId(42) });
  assert.deepEqual(userSteam({ storeIds: [{ namespace: 'steam', id: '42' }], storeIdentities: [] }), {
    accountId: '42', steamId64: steamId64FromAccountId(42),
  });
  assert.equal(userSteam({ storeIds: [{ namespace: 'epic', id: 'x' }], storeIdentities: [] }), null);
});

const DECISIONS: [string, string | null, string | null, string][] = [
  ['same id adopts', '42', '42', 'adopt'],
  ['no id here adopts', null, '42', 'adopt'],
  ['a different id may move saves', '7', '42', 'migrate'],
  ['no steam id on the user does nothing', '7', null, 'skip'],
];

for (const [name, local, mine, expected] of DECISIONS) {
  test(`decision: ${name}`, () => {
    const steam = mine === null ? null : userSteam(user(mine));
    assert.equal(decideStoreId(local, steam), expected);
  });
}

test('embedded warnings: known says saves may not load, likely is softer', () => {
  assert.match(embeddedWarning('known'), /keeps your ID inside its save files.*may not load after the change/);
  assert.match(embeddedWarning('likely'), /may keep your ID/);
  assert.doesNotMatch(embeddedWarning('likely'), /may not load after the change/);
});

const plan: MigrationPlan = {
  namespace: 'steam', old: '7', new: '42',
  games: [
    { gameId: 'a', directories: [{ from: 'x\\7\\a', to: 'x\\42\\a' }] },
    { gameId: 'b', directories: [{ from: 'x\\7\\b', to: 'x\\42\\b' }] },
  ],
  embedded: [{ gameId: 'a', certainty: 'known' }],
};

test('progress: each game keeps its latest step; rows follow', () => {
  let run = emptyRun();
  run = applyProgress(run, { gameId: 'a', step: 'rename', done: 0, total: 2 });
  let rows = migrationRows(plan, run, (id) => id.toUpperCase());
  assert.deepEqual(rows.map((r) => r.state), ['working', 'waiting']);
  assert.equal(rows[0]?.title, 'A');
  assert.deepEqual(rows[0]?.folders, ['x\\7\\a \u2192 x\\42\\a']);
  assert.equal(rows[0]?.warning, embeddedWarning('known'));
  assert.equal(rows[1]?.warning, null);
  run = applyProgress(run, { gameId: 'a', step: 'marked', done: 1, total: 2 });
  rows = migrationRows(plan, run, String);
  assert.equal(rows[0]?.state, 'done');
  assert.equal(overallProgress(rows), 0.5);
});

const failedReport: MigrationReport = {
  namespace: 'steam', old: '7', new: '42', complete: false,
  games: [
    { gameId: 'a', step: 'done', renamed: [] },
    { gameId: 'b', step: 'failed', renamed: [], error: { code: 'x', message: 'In use.' } },
  ],
};

test('a failed report: the failed game shows its error, the done one stays done, retry clears only the failure', () => {
  const run = applyReport(emptyRun(), failedReport);
  const rows = migrationRows(plan, run, String);
  assert.deepEqual(rows.map((r) => r.state), ['done', 'failed']);
  assert.equal(rows[1]?.error, 'In use.');
  const again = migrationRows(plan, beginAttempt(run), String);
  assert.deepEqual(again.map((r) => r.state), ['done', 'waiting']);
  assert.equal(again[1]?.error, null);
});

test('a running game blocks its row', () => {
  const rows = migrationRows(plan, { ...emptyRun(), blocked: ['b'] }, String);
  assert.deepEqual(rows.map((r) => r.state), ['waiting', 'blocked']);
});

test('error text', () => {
  assert.equal(gameRunningText(['Frostline Survey']), 'Close Frostline Survey first, then try again.');
  assert.equal(gameRunningText([]), 'Close the games that are running first, then try again.');
  assert.match(failedText(1), /^One game could not be moved/);
  assert.match(failedText(3), /^3 games could not be moved/);
});

// The agreement rule: the store identity and the emulator's Steam id move together.

function fake(local: string | null, plans: MigrationPlan) {
  const calls: string[] = [];
  let emulator = local === null ? null : { accountName: 'Sam', steamId64: steamId64FromAccountId(Number(local)), language: 'german', generated: true };
  const api: MigrationApi = {
    storeIds: async () => user('42'),
    planStoreIdMigration: async () => plans,
    migrateStoreId: async () => failedReport,
    setStoreId: async (_namespace, id) => void calls.push(`id:${id}`),
    setStoreIdentity: async (input) => void calls.push(`store:${input.accountId}`),
    getIdentity: async () => {
      if (!emulator) throw new Error('none');
      return { ...emulator };
    },
    setIdentity: async (next) => {
      emulator = { ...next };
      calls.push(`emulator:${next.steamId64}`);
      return next;
    },
  };
  return { api, calls, emulator: () => emulator };
}

const empty: MigrationPlan = { ...plan, games: [], embedded: [] };

test('adopting sets the store identity and the emulator id, keeping name and language', async () => {
  const { api, calls, emulator } = fake('7', empty);
  await adoptStoreId(api, { accountId: '42', steamId64: steamId64FromAccountId(42) });
  assert.deepEqual(calls, ['store:42', `emulator:${steamId64FromAccountId(42)}`]);
  assert.deepEqual(emulator(), { accountName: 'Sam', steamId64: steamId64FromAccountId(42), language: 'german', generated: false });
});

test('an empty plan adopts silently: both ids agree, no dialog', async () => {
  const { api, calls } = fake('7', empty);
  assert.deepEqual(await reconcileStoreId(api), { kind: 'adopted' });
  assert.deepEqual(calls, ['store:42', `emulator:${steamId64FromAccountId(42)}`]);
});

test('the same id adopts without touching the emulator', async () => {
  const { api, calls } = fake('42', plan);
  assert.deepEqual(await reconcileStoreId(api), { kind: 'adopted' });
  assert.deepEqual(calls, ['store:42']);
});

test('a plan with games waits: nothing is set until it completes', async () => {
  const { api, calls } = fake('7', plan);
  const result = await reconcileStoreId(api);
  assert.equal(result.kind, 'pending');
  assert.deepEqual(calls, []);
});

test('runMigration with alsoSetStoreId sets the id once, after the move and before the identity; not without it', async () => {
  const done: MigrationReport = { ...failedReport, complete: true, games: failedReport.games.map((game) => ({ ...game, step: 'done', error: undefined })) };
  for (const flag of [true, false]) {
    const { api, calls } = fake('7', plan);
    const order: string[] = [];
    const wrapped: MigrationApi = {
      ...api,
      migrateStoreId: async () => (order.push('migrate'), done),
      setStoreId: async (_namespace, id) => void order.push(`setStoreId:${id}`),
      setStoreIdentity: async (input) => (order.push('identity'), api.setStoreIdentity(input)),
    };
    const outcome = await runMigration(wrapped, plan, { accountId: '42', steamId64: steamId64FromAccountId(42) }, flag);
    assert.equal(outcome.kind, 'done');
    assert.deepEqual(order, flag ? ['migrate', 'setStoreId:42', 'identity'] : ['migrate', 'identity']);
    assert.equal(calls.some((call) => call.startsWith('id:')), false);
  }
});

function restartApi() {
  const writes: string[] = [];
  const api = {
    storeIds: async () => user('42'),
    getIdentity: async () => ({
      accountName: 'A', steamId64: steamId64FromAccountId(7), language: 'english', generated: false,
    }),
    planStoreIdMigration: async () => plan,
    setStoreIdentity: async () => void writes.push('setStoreIdentity'),
    setIdentity: async () => void writes.push('setIdentity'),
  } as unknown as MigrationApi;
  return { api, writes };
}

test('a postponed plan is found again after a restart as a notice, not a dialog', async () => {
  const { api, writes } = restartApi();
  const joined = await compareStoreIds(api, 'join');
  assert.ok(joined.kind === 'pending' && joined.dialog);
  // "Later" writes nothing, so the data still says the same after a restart.
  const again = await compareStoreIds(api, 'restore');
  assert.ok(again.kind === 'pending');
  assert.equal(again.dialog, false);
  assert.deepEqual(again.plan, plan);
  assert.deepEqual(writes, []);
});

test('needsCore leaves the join unsettled and shows nothing', async () => {
  const { api, writes } = restartApi();
  assert.deepEqual(await compareStoreIds(gateBeta12(api), 'join'), { kind: 'later' });
  assert.deepEqual(await compareStoreIds(gateBeta12(api), 'restore'), { kind: 'later' });
  // Only the plan refused (the ids were readable) is the same answer.
  const planOnly = { ...api, planStoreIdMigration: gateBeta12(api).planStoreIdMigration };
  assert.deepEqual(await compareStoreIds(planOnly, 'join'), { kind: 'later' });
  assert.deepEqual(writes, []);
  const failing = { ...api, storeIds: async () => Promise.reject({ code: 'internal', message: 'x' }) };
  await assert.rejects(compareStoreIds(failing, 'join'));
});
