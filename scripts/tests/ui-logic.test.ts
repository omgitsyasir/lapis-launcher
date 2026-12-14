import assert from 'node:assert/strict';
import { test } from 'node:test';
import { corsMode, loadable, userLoadable } from '../../src/lib/image-url.ts';
import { allHidden } from '../../src/lib/library-empty.ts';
import { noticeText } from '../../src/lib/status.ts';
import { p2pStatusPill } from '../../src/lib/p2p-status.ts';
import type { P2pState, P2pStatus } from '../../src/lib/p2p-types.ts';
import type { UninstallPlan } from '../../src/lib/play-types.ts';
import { uniqueLabels } from '../../src/lib/labels.ts';
import { hasWork, uninstallDoneText } from '../../src/lib/uninstall-plan.ts';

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

test('noticeText knows scriptsSkipped and never returns undefined', () => {
  assert.equal(
    noticeText({ type: 'scriptsSkipped' }),
    "Scripts are turned off, so this game's scripts were skipped.",
  );
  const unknown = noticeText({ type: 'brandNew' } as never);
  assert.ok(unknown.length > 0 && unknown.includes('brandNew'));
});

test('loadable and userLoadable', () => {
  const https = 'https://cdn.example.com/a.png';
  assert.equal(loadable(https), false);
  assert.equal(userLoadable(https), true);
  for (const ok of ['data:image/png;base64,AA', '/a.png', 'asset://x/y', 'http://asset.localhost/y']) {
    assert.equal(loadable(ok), true, ok);
    assert.equal(userLoadable(ok), true, ok);
  }
  for (const bad of ['http://example.com/a.png', 'javascript:alert(1)', 'file:///a.png', '//host/a.png', 'https://', 'not a url', '']) {
    assert.equal(loadable(bad), false, bad);
    assert.equal(userLoadable(bad), false, bad);
  }
  assert.equal(userLoadable(null), false);
});

test('corsMode', () => {
  assert.equal(corsMode('asset://localhost/a.png'), 'anonymous');
  assert.equal(corsMode('http://asset.localhost/a.png'), 'anonymous');
  assert.equal(corsMode('/a.png'), 'anonymous');
  assert.equal(corsMode('data:image/png;base64,AA'), undefined);
  assert.equal(corsMode('https://cdn.example.com/a.png'), undefined);
});

test('allHidden', () => {
  assert.equal(allHidden([], false), false);
  assert.equal(allHidden([{ hidden: true }, { hidden: true }], false), true);
  assert.equal(allHidden([{ hidden: true }, { hidden: false }], false), false);
  assert.equal(allHidden([{ hidden: true }], true), false);
});

test('uniqueLabels keeps the first spelling and order', () => {
  assert.deepEqual(
    uniqueLabels(['DualShock Controller Support', 'Steam Achievements', 'dualshock controller support ', ' ']),
    ['DualShock Controller Support', 'Steam Achievements'],
  );
});

test('uninstallDoneText', () => {
  const item = {} as UninstallPlan['items'][number];
  assert.equal(uninstallDoneText('G', { removed: [], recordRemoved: true }), 'G removed from the library.');
  assert.equal(uninstallDoneText('G', { removed: [item as never], recordRemoved: true }), 'G uninstalled and removed from the library.');
  assert.equal(uninstallDoneText('G', { removed: [item as never], recordRemoved: false }), 'G uninstalled.');
});
