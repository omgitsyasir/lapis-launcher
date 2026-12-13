import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  deriveSetup, parseStoreId, primaryAction, relativeToInstall,
} from '../../src/lib/setup-logic.ts';
import { statusOf } from '../../src/lib/status.ts';

const base = { setup: 'ready', canPlay: true, running: false, resumable: false } as const;

test('primaryAction follows the setup status', () => {
  assert.equal(primaryAction(base), 'play');
  assert.equal(primaryAction({ ...base, canPlay: false }), 'unavailable');
  assert.equal(primaryAction({ ...base, setup: 'needsSetup', canPlay: false }), 'setup');
  assert.equal(primaryAction({ ...base, setup: 'notInstalled', canPlay: false }), 'notInstalled');
  assert.equal(primaryAction({ ...base, setup: 'notInstalled', canPlay: false, resumable: true }), 'resume');
});

test('a running game is stopped whatever the status says', () => {
  for (const setup of ['ready', 'needsSetup', 'notInstalled'] as const) {
    assert.equal(primaryAction({ setup, canPlay: false, running: true, resumable: true }), 'stop');
  }
});

test('deriveSetup mirrors the engine for every state', () => {
  const dir = 'C:\\Games\\A';
  const of = (state: Parameters<typeof deriveSetup>[0]['state'], actions?: unknown[], installDir: string | null = dir) =>
    deriveSetup({ state, installDir, actions });
  for (const state of ['Catalog', 'Available', 'Queued', 'Transferring'] as const) {
    assert.equal(of(state, [{}]), 'notInstalled', state);
  }
  assert.equal(of('Installed', [{}], null), 'notInstalled');
  assert.equal(of('Running', []), 'ready');
  assert.equal(of('Suspended', []), 'ready');
  assert.equal(of('Installed', [{}]), 'ready');
  assert.equal(of('Installed'), 'ready');
  assert.equal(of('Installed', []), 'needsSetup');
  assert.equal(of('Staged', [{}]), 'needsSetup');
  assert.equal(of('Broken', [{}]), 'needsSetup');
});

test('statusOf says Needs setup for an installed game with nothing to launch', () => {
  assert.deepEqual(statusOf({ state: 'Installed', setup: 'needsSetup' }), { label: 'Needs setup', tone: 'warn' });
  assert.deepEqual(statusOf({ state: 'Installed', setup: 'ready' }), { label: 'Installed', tone: 'installed' });
  assert.deepEqual(statusOf({ state: 'Staged', setup: 'needsSetup' }), { label: 'Needs setup', tone: 'warn' });
  assert.equal(statusOf({ state: 'Broken', setup: 'needsSetup' }).label, 'Broken');
});

test('parseStoreId accepts a Steam number or namespace:id', () => {
  assert.deepEqual(parseStoreId('1245620'), { ok: true, id: 'steam:1245620' });
  assert.deepEqual(parseStoreId(' steam:1 '), { ok: true, id: 'steam:1' });
  assert.deepEqual(parseStoreId('Epic:abc'), { ok: true, id: 'epic:abc' });
  for (const bad of ['', 'steam:', 'a b', 'steam:1 2', ':1']) {
    assert.equal(parseStoreId(bad).ok, false, JSON.stringify(bad));
  }
});

test('relativeToInstall strips the install folder when the file is inside it', () => {
  assert.equal(relativeToInstall('C:\\Games\\A', 'C:\\Games\\A\\bin\\Game.exe'), 'bin\\Game.exe');
  assert.equal(relativeToInstall('C:\\Games\\A\\', 'c:/games/a/Game.exe'), 'Game.exe');
  assert.equal(relativeToInstall('/opt/game', '/opt/game/run.sh'), 'run.sh');
  assert.equal(relativeToInstall('/opt/game', '/opt/Game/run.sh'), '/opt/Game/run.sh');
  assert.equal(relativeToInstall('C:\\Games\\A', 'C:\\Games\\AB\\Game.exe'), 'C:\\Games\\AB\\Game.exe');
  assert.equal(relativeToInstall('C:\\Games\\A', 'D:\\Other\\Game.exe'), 'D:\\Other\\Game.exe');
  assert.equal(relativeToInstall(null, 'C:\\x.exe'), 'C:\\x.exe');
});
