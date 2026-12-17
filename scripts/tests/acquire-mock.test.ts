import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockAcquire } from '../../src/lib/adapter/mock-acquire.ts';
import { mockExtensions } from '../../src/lib/mock/extensions.ts';
import { mockRegistry } from '../../src/lib/mock/registry.ts';
import { acquireRequest } from '../../src/lib/registry-logic.ts';
import type { EngineEvent, GameEntity, GameState, InstalledExtension, TransferJob } from '../../src/lib/types.ts';

const keys = (list: { key: string }[]) => list.map((item) => item.key);

test('mockRegistry buckets enabled approved capabilities and skips the rest', () => {
  const reg = mockRegistry(mockExtensions());
  assert.deepEqual(keys(reg.metadata), ['metadata:steam', 'metadata:igdb']);
  assert.deepEqual(keys(reg.acquisition), []);
  assert.deepEqual(keys(reg.overlay), ['overlay:steam-emulator']);
  assert.deepEqual(keys(reg.companion), ['companion:hud']);
  assert.deepEqual(keys(reg.remote), ['remote:store']);
});

// The mock has no acquisition provider of its own; this test brings one.
const TEST_PROVIDER: InstalledExtension = {
  id: 'test-acq-depot', displayName: 'Depot downloader', kind: 'Acquisition', enabled: true,
  source: 'github', sourceKey: 'github:test/extensions', isExecutable: true, version: '1.0.0',
  folder: 'extensions/test-acq-depot/1.0.0', permissions: ['network', 'gameFiles'],
  provides: ['acquisition:depot'], problem: null, installedAt: '2026-11-01T00:00:00Z',
};

function host() {
  const overview = mockExtensions();
  overview.extensions.push({ ...TEST_PROVIDER });
  const game = { id: 'g1', canonicalId: 'steam:620', title: 'Portal 2', state: 'Available' } as GameEntity;
  const jobs: TransferJob[] = [];
  const events: EngineEvent[] = [];
  const moves: [string, GameState][] = [];
  const api = createMockAcquire({
    overview,
    games: () => [game],
    jobs: () => jobs,
    emit: (event) => void events.push(event),
    move: (id, state) => void moves.push([id, state]),
  });
  return { api, overview, jobs, events, moves };
}

const request = (driver = 'depot') =>
  acquireRequest({ canonicalId: 'steam:620', title: 'Portal 2' }, driver, 'D:\\Games');
const code = (promise: Promise<unknown>) => promise.then(() => null, (e: { code: string }) => e.code);

test('enqueue creates a Queued job, moves the game and emits events', async () => {
  const { api, jobs, events, moves } = host();
  const result = await api.enqueueTransfer(request());
  assert.equal(result.alreadyActive, false);
  assert.equal(result.job.state, 'Queued');
  assert.equal(result.job.driverKey, 'depot');
  assert.equal(result.job.sourceLabel, 'Depot downloader');
  assert.equal(result.job.destination, 'D:\\Games');
  assert.equal(result.job.gameId, 'g1');
  assert.equal(jobs.length, 1);
  assert.deepEqual(moves, [['g1', 'Queued']]);
  assert.equal(events[0].type, 'transferChanged');
});

test('enqueueing the same game again reports the job already active', async () => {
  const { api, jobs } = host();
  const first = await api.enqueueTransfer(request());
  const again = await api.enqueueTransfer(request());
  assert.equal(again.alreadyActive, true);
  assert.equal(again.job.id, first.job.id);
  assert.equal(jobs.length, 1);
});

test('an unknown provider, a disabled one or a bad destination is refused', async () => {
  const { api, overview } = host();
  assert.equal(await code(api.enqueueTransfer(request('nope'))), 'transfer.unknownProvider');
  assert.equal(await code(api.enqueueTransfer({ ...request(), destination: 'relative' })), 'transfer.badDestination');
  const depot = overview.extensions.find((item) => item.id === TEST_PROVIDER.id);
  if (depot) depot.enabled = false;
  assert.equal(await code(api.enqueueTransfer(request())), 'transfer.unknownProvider');
  assert.deepEqual((await api.listRegistry()).acquisition, []);
});
