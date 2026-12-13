import assert from 'node:assert/strict';
import { test } from 'node:test';
import { p2pStatusPill } from '../../src/lib/p2p-status.ts';
import type { P2pState, P2pStatus } from '../../src/lib/p2p-types.ts';
import type { UninstallPlan } from '../../src/lib/play-types.ts';
import { hasWork } from '../../src/lib/uninstall-plan.ts';

const plan = (items: number, removeRecord: boolean): UninstallPlan => ({
  gameId: 'g', items: Array.from({ length: items }, () => ({}) as UninstallPlan['items'][number]),
  kept: [], safetySnapshot: false, removeRecord, stateAfter: null,
});

test('hasWork', () => {
  assert.equal(hasWork(null), false);
  assert.equal(hasWork(plan(0, false)), false);
  assert.equal(hasWork(plan(0, true)), true);
  assert.equal(hasWork(plan(2, false)), true);
});

const status = (installed: boolean, state: P2pState): P2pStatus => ({
  state, detail: null, deviceId: null, deviceName: null, version: null, installed, enabled: true,
});

test('p2pStatusPill', () => {
  assert.equal(p2pStatusPill(null).label, 'Not installed');
  assert.equal(p2pStatusPill(status(false, 'unavailable')).label, 'Not installed');
  assert.equal(p2pStatusPill(status(true, 'unavailable')).label, 'Off');
  assert.equal(p2pStatusPill(status(true, 'running')).label, 'Running');
});
