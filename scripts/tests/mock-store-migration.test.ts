import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockUserIdentity } from '../../src/lib/adapter/mock-user-identity.ts';
import type { LegacyStore } from '../../src/lib/adapter/mock-store-migration.ts';
import { accountIdFromUserId } from '../../src/lib/store-id.ts';
import { FIXTURE_USER_ID } from '../../src/lib/mock/identity-fixtures.ts';
import { reconcileStoreId, runMigration, userSteam, type MigrationApi } from '../../src/lib/store-id-migration.ts';
import type { EngineEvent, GameEntity } from '../../src/lib/types.ts';

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
// 'three' is the library's running game: the mock blocks on it, never on a stopped one.
const games = ['one', 'two', 'three', 'four'].map(
  (id) => ({ id, title: `Game ${id}`, state: id === 'three' ? 'Running' : 'Installed' }) as GameEntity,
);
const USER = String(accountIdFromUserId(FIXTURE_USER_ID));

function rig(legacyStore: LegacyStore) {
  const events: EngineEvent[] = [];
  const made = createMockUserIdentity({
    emit: (event) => void events.push(event), initial: 'none', approveMs: 5, stepMs: 5,
    migrateStepMs: 2, legacyStore, games: () => games,
  });
  let emulator = { accountName: 'Player', steamId64: '76561198000000007', language: 'english', generated: true };
  const api: MigrationApi = {
    ...made.api,
    getIdentity: async () => ({ ...emulator }),
    setIdentity: async (next) => ((emulator = { ...next }), next),
  };
  return { ...made, api, events, emulator: () => emulator };
}

async function joined(legacy: LegacyStore) {
  const made = rig(legacy);
  await made.api.beginJoin();
  await wait(30);
  return made;
}

test('before a join the user has only what this device stored; after it, the fixture user\'s Steam id', async () => {
  const { api } = rig('none');
  assert.deepEqual(await api.storeIds(), { storeIds: [], storeIdentities: [] });
  const made = await joined('none');
  assert.equal(userSteam(await made.api.storeIds())?.accountId, USER);
});

test('without the flag the plan lists no games: the join adopts silently and sets the store identity', async () => {
  const { api, peek, emulator } = await joined('none');
  assert.deepEqual((await api.planStoreIdMigration('steam', '7', USER)).games, []);
  assert.deepEqual(await reconcileStoreId(api), { kind: 'adopted' });
  assert.equal(peek().storeIdentity?.accountId, USER);
  assert.equal(emulator().generated, false);
  assert.match(emulator().steamId64, new RegExp(`${USER}$|^\\d+$`));
});

test('?legacy-store=1: three real games, one known and one likely embedded, folders to rename', async () => {
  const { api, peek } = await joined('ok');
  const result = await reconcileStoreId(api);
  assert.equal(result.kind, 'pending');
  assert.equal(peek().storeIdentity, null, 'nothing is set until the migration completes');
  if (result.kind !== 'pending') return;
  assert.deepEqual(result.plan.games.map((g) => g.gameId), ['one', 'two', 'three']);
  assert.ok(result.plan.games.every((g) => g.directories.length > 0));
  assert.deepEqual(result.plan.embedded, [
    { gameId: 'one', certainty: 'known' }, { gameId: 'two', certainty: 'likely' },
  ]);
});

test('?legacy-store=1: the first try hits a running game, the second migrates with progress and adopts', async () => {
  const { api, peek, events } = await joined('ok');
  const result = await reconcileStoreId(api);
  if (result.kind !== 'pending') return assert.fail('expected a plan');
  const first = await runMigration(api, result.plan, result.user);
  assert.deepEqual(first, { kind: 'running', gameIds: ['three'] });
  assert.equal(peek().storeIdentity, null);
  const second = await runMigration(api, result.plan, result.user);
  assert.deepEqual(second, { kind: 'done' });
  assert.equal(peek().storeIdentity?.accountId, USER);
  const steps = events.flatMap((e) => (e.type === 'storeIdMigrationProgress' && e.gameId === 'one' ? [e.step] : []));
  assert.deepEqual(steps, ['snapshot', 'rename', 'marked']);
  const last = events.filter((e) => e.type === 'storeIdMigrationProgress').at(-1);
  assert.ok(last?.type === 'storeIdMigrationProgress' && last.total === 3 && last.done === 3);
});

test('?legacy-store=fail: one game fails at rename, the others are done; Retry finishes it', async () => {
  const { api, peek } = await joined('fail');
  const result = await reconcileStoreId(api);
  if (result.kind !== 'pending') return assert.fail('expected a plan');
  const failed = await runMigration(api, result.plan, result.user);
  assert.equal(failed.kind, 'failed');
  if (failed.kind !== 'failed') return;
  assert.deepEqual(failed.report?.games.map((g) => [g.gameId, g.step]), [
    ['one', 'done'], ['two', 'failed'], ['three', 'done'],
  ]);
  assert.equal(failed.report?.complete, false);
  assert.match(failed.message, /^One game could not be moved/);
  assert.equal(peek().storeIdentity, null);
  assert.deepEqual(await runMigration(api, result.plan, result.user), { kind: 'done' });
  assert.equal(peek().storeIdentity?.accountId, USER);
});
