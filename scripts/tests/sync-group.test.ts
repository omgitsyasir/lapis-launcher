import assert from 'node:assert/strict';
import { test } from 'node:test';
import { groupHeader, isGroupRemote, memberText } from '../../src/lib/sync-group.ts';
import { joinDevices } from '../../src/lib/sync-logic.ts';
import type { RemoteState } from '../../src/lib/sync-types.ts';

const NOW = Date.parse('2026-12-16T12:00:00Z');
const ago = (minutes: number) => new Date(NOW - minutes * 60_000).toISOString();
const status = (state: RemoteState, code?: string) => ({ status: { state, code } });

test('the group remote is the lapis-p2p-sync one', () => {
  assert.equal(isGroupRemote({ extensionId: 'lapis-p2p-sync' }), true);
  assert.equal(isGroupRemote({ extensionId: 'lapis-remote-store' }), false);
});

test('the header chip says how the device group stands and offers one action', () => {
  assert.equal(groupHeader(null), null);
  assert.deepEqual(groupHeader(status('ok')), {
    label: 'Syncing with your devices', tone: 'installed', action: null,
  });
  assert.deepEqual(groupHeader(status('degraded')), {
    label: 'Some devices are offline', tone: 'warn', action: null,
  });
  const offline = groupHeader(status('offline', 'remote.offline'));
  assert.equal(offline?.label, 'Peer-to-peer is not running');
  assert.equal(offline?.action?.kind, 'p2pSettings');
  const broken = groupHeader(status('error', 'remote.daemon-not-configured'));
  assert.equal(broken?.tone, 'error');
  assert.deepEqual(broken?.action, { kind: 'repair', label: 'Repair' });
  assert.equal(groupHeader(status('error', 'remote.other'))?.action, null);
  assert.equal(groupHeader(status('locked'))?.tone, 'warn');
});

test('member text: one label per state, the last pull alongside, stuck says when', () => {
  assert.equal(memberText(null, NOW), null);
  assert.equal(memberText({ state: 'ok' }, NOW), 'Up to date');
  assert.equal(memberText({ state: 'behind', lastPullAt: ago(2) }, NOW), 'Catching up · last pulled 2 min ago');
  assert.equal(memberText({ state: 'offline', lastPullAt: null }, NOW), 'Offline');
  assert.equal(memberText({ state: 'stuck', lastPullAt: ago(180) }, NOW), 'Stuck: last pulled 3 h ago');
  assert.equal(memberText({ state: 'stuck' }, NOW), 'Stuck');
  assert.equal(memberText({ state: 'new' }, NOW), null);
  assert.equal(memberText({ state: 'new', lastPullAt: ago(2) }, NOW), 'Last pulled 2 min ago');
});

test('a device row carries its member', () => {
  const member = { deviceId: 'P', engineDeviceId: 'e', state: 'behind' };
  const rows = joinDevices(
    [{ deviceId: 'e', name: 'E', os: 'linux', isThisDevice: false, lastSeenAt: null, lastSyncAt: null, via: [] }],
    [{ deviceId: 'P', name: 'E', role: 'full', state: 'connected-lan', transport: 'lan', rttMillis: 1, linking: false }],
    [member],
  );
  assert.equal(rows[0]?.member?.state, 'behind');
  assert.equal(joinDevices([], [], [])[0]?.member, undefined);
});
