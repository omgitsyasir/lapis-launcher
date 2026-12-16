import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  canLock, countdown, isOpenableUrl, datasetSummary, isEncrypted, joinDevices, lastSyncedText, osLabel, overallChip,
  overallState, remoteAction, remoteChip, remoteProvider, sortDatasets, usageShare, validDeviceName, viaText,
} from '../../src/lib/sync-logic.ts';
import type { DeviceMember, P2pDevice } from '../../src/lib/p2p-types.ts';
import type { Dataset, DeviceDto, RemoteStatus } from '../../src/lib/sync-types.ts';

const ALL: Dataset[] = ['library', 'playtime', 'achievements', 'history', 'configProfiles', 'saves'];
const remote = (config: Record<string, unknown>, status: RemoteStatus, lastSyncAt: string | null = null) =>
  ({ config, status, lastSyncAt });
const NOW = Date.parse('2026-12-16T12:00:00Z');
const ago = (minutes: number) => new Date(NOW - minutes * 60_000).toISOString();

test('datasets: everything, a short list, or a count; always in the engine order', () => {
  assert.equal(datasetSummary([...ALL].reverse()), 'Everything');
  assert.equal(datasetSummary(['saves']), 'Saves');
  assert.equal(datasetSummary(['saves', 'library']), 'Library, Saves');
  assert.equal(datasetSummary(['saves', 'library', 'history']), 'Library, Play history, Saves');
  assert.equal(datasetSummary(['saves', 'library', 'history', 'playtime']), 'Library, Playtime and 2 more');
  assert.deepEqual(sortDatasets(['saves', 'library']), ['library', 'saves']);
});

test('the provider comes from backend, or the older provider key', () => {
  assert.equal(remoteProvider({ backend: 'gdrive' }), 'gdrive');
  assert.equal(remoteProvider({ provider: 'onedrive' }), 'onedrive');
  assert.equal(remoteProvider({ backend: 'fs' }), 'fs');
  assert.equal(remoteProvider({ backend: 'something-new' }), 'other');
  assert.equal(remoteProvider({}), 'other');
  assert.equal(remoteProvider({ backend: 'other' }), 'other');
});

test('chips: one label and tone per state; syncing wins', () => {
  assert.deepEqual(remoteChip('ok'), { label: 'Connected', tone: 'installed' });
  assert.deepEqual(remoteChip('degraded'), { label: 'Partly working', tone: 'warn' });
  assert.deepEqual(remoteChip('offline'), { label: 'Offline', tone: 'neutral' });
  assert.deepEqual(remoteChip('authRequired'), { label: 'Sign-in needed', tone: 'warn' });
  assert.deepEqual(remoteChip('locked'), { label: 'Locked', tone: 'warn' });
  assert.deepEqual(remoteChip('error'), { label: 'Error', tone: 'error' });
  assert.deepEqual(remoteChip('ok', true), { label: 'Syncing', tone: 'syncing' });
});

test('the main action follows the status', () => {
  const act = (backend: string, status: RemoteStatus, extra: Record<string, unknown> = {}) =>
    remoteAction(remote({ backend, ...extra }, status))?.label ?? null;
  assert.equal(act('gdrive', { state: 'authRequired', action: 'authorize' }), 'Sign in');
  assert.equal(act('onedrive', { state: 'authRequired', action: 'authorize' }), 'Sign in');
  assert.equal(act('s3', { state: 'authRequired', action: 'editConfig' }), 'Edit settings');
  assert.equal(act('gdrive', { state: 'authRequired', action: 'editConfig' }), 'Edit settings');
  assert.equal(act('gdrive', { state: 'locked', action: 'unlock' }), 'Unlock');
  assert.equal(act('gdrive', { state: 'locked', action: 'create' }), 'Set a passphrase');
  assert.equal(act('gdrive', { state: 'ok' }), null);
});

test('a key-based remote never shows Sign in', () => {
  for (const backend of ['s3', 'webdav', 'fs']) {
    const found = remoteAction(remote({ backend }, { state: 'authRequired', action: 'authorize' }));
    assert.equal(found?.kind, 'editConfig', backend);
  }
});

test('encryption none never shows a passphrase step or Lock', () => {
  const none = { backend: 'gdrive', encryption: 'none' };
  assert.equal(remoteAction(remote(none, { state: 'locked', action: 'unlock' })), null);
  assert.equal(remoteAction(remote(none, { state: 'locked', action: 'create' })), null);
  assert.equal(canLock(remote(none, { state: 'ok' })), false);
  assert.equal(isEncrypted({}), true);
  assert.equal(isEncrypted({ encryption: 'xchacha20poly1305-argon2id' }), true);
  assert.equal(canLock(remote({ backend: 'gdrive' }, { state: 'ok' })), true);
  assert.equal(canLock(remote({ backend: 'gdrive' }, { state: 'locked', action: 'unlock' })), false);
});

test('the usage bar needs both numbers', () => {
  assert.equal(usageShare({}), null);
  assert.equal(usageShare({ usedBytes: 5 }), null);
  assert.equal(usageShare({ quotaBytes: 5 }), null);
  assert.equal(usageShare({ usedBytes: 5, quotaBytes: 0 }), null);
  assert.equal(usageShare({ usedBytes: 5, quotaBytes: 20 }), 0.25);
  assert.equal(usageShare({ usedBytes: 50, quotaBytes: 20 }), 1);
});

test('overall state: off, syncing, needs attention, synced with the latest time', () => {
  const ok = remote({}, { state: 'ok' }, ago(30));
  const newer = remote({}, { state: 'ok' }, ago(4));
  const bad = remote({}, { state: 'authRequired', action: 'authorize' });
  assert.deepEqual(overallState([], null, false), { kind: 'off' });
  assert.deepEqual(overallState([], null, true), { kind: 'off' });
  assert.deepEqual(overallState([ok], null, true), { kind: 'syncing' });
  assert.deepEqual(overallState([ok], { state: 'syncing', lastSyncAt: null }, false), { kind: 'syncing' });
  assert.deepEqual(overallState([ok, bad], null, false), { kind: 'attention' });
  assert.deepEqual(overallState([ok], { state: 'error', lastSyncAt: null }, false), { kind: 'attention' });
  assert.deepEqual(overallState([ok, newer], null, false), { kind: 'synced', at: ago(4) });
  assert.deepEqual(overallState([remote({}, { state: 'ok' })], { state: 'idle', lastSyncAt: ago(9) }, false), { kind: 'synced', at: ago(9) });
});

test('overall chip text', () => {
  assert.deepEqual(overallChip({ kind: 'off' }, NOW), { label: 'Off', tone: 'neutral' });
  assert.deepEqual(overallChip({ kind: 'syncing' }, NOW), { label: 'Syncing', tone: 'syncing' });
  assert.deepEqual(overallChip({ kind: 'attention' }, NOW), { label: 'Needs attention', tone: 'warn' });
  assert.deepEqual(overallChip({ kind: 'synced', at: ago(4) }, NOW), { label: 'Synced 4 min ago', tone: 'installed' });
  assert.deepEqual(overallChip({ kind: 'synced', at: null }, NOW), { label: 'Synced', tone: 'installed' });
});

test('device names are 1 to 64 characters once trimmed', () => {
  assert.equal(validDeviceName(''), false);
  assert.equal(validDeviceName('   '), false);
  assert.equal(validDeviceName(' Deck '), true);
  assert.equal(validDeviceName('x'.repeat(64)), true);
  assert.equal(validDeviceName('x'.repeat(65)), false);
  assert.equal(osLabel('macos'), 'macOS');
  assert.equal(osLabel(null), 'Unknown system');
});

const engine = (deviceId: string, name: string, over: Partial<DeviceDto> = {}): DeviceDto => ({
  deviceId, name, os: 'linux', isThisDevice: false, lastSeenAt: null, lastSyncAt: ago(120), via: ['r1'], ...over,
});
const paired = (deviceId: string, name: string, linking = false, state = 'connected-lan'): P2pDevice => ({
  deviceId, name, role: linking ? 'restricted' : 'full', state, transport: null, rttMillis: null, linking,
});
const member = (deviceId: string, engineDeviceId: string | null, online: boolean | null = true): DeviceMember =>
  ({ deviceId, engineDeviceId, online });

test('the device join: this device never has a row; members link the two sides', () => {
  const rows = joinDevices(
    [engine('dev-desktop', 'Desktop', { isThisDevice: true }), engine('dev-deck', 'Steam Deck')],
    [paired('P1', 'Deck (paired)')],
    [member('P1', 'dev-deck')],
  );
  assert.equal(rows.length, 1);
  assert.deepEqual(
    [rows[0].name, rows[0].engineDeviceId, rows[0].p2pDeviceId, rows[0].linking, rows[0].online, rows[0].os],
    ['Steam Deck', 'dev-deck', 'P1', false, true, 'linux'],
  );
  assert.deepEqual(rows[0].via, ['r1']);
});

test('a paired device with no engine device still has a row, and a linking one is flagged', () => {
  const rows = joinDevices([], [paired('P2', 'Laptop', true, 'connected-wan'), paired('P3', 'Phone', false, 'disconnected')], []);
  assert.deepEqual(rows.map((r) => [r.name, r.linking, r.online, r.engineDeviceId, r.lastSyncAt]), [
    ['Laptop', true, true, null, null], ['Phone', false, false, null, null],
  ]);
});

test('an engine device nobody paired is still listed, offline', () => {
  const rows = joinDevices([engine('dev-x', 'Old PC')], [], []);
  assert.deepEqual([rows[0].p2pDeviceId, rows[0].online, rows[0].linking], [null, false, false]);
});

test('the member decides online over the connection state', () => {
  const rows = joinDevices([engine('e', 'E')], [paired('P', 'E', false, 'disconnected')], [member('P', 'e', true)]);
  assert.equal(rows[0].online, true);
  const off = joinDevices([engine('e', 'E')], [paired('P', 'E', false, 'connected-lan')], [member('P', 'e', false)]);
  assert.equal(off[0].online, false);
});

test('last synced and via text', () => {
  assert.equal(lastSyncedText(ago(120), NOW), 'Last synced 2 h ago');
  assert.equal(lastSyncedText(null, NOW), 'Never synced');
  const remotes = [{ remoteId: 'r1', name: 'Google Drive' }, { remoteId: 'r2', name: 'S3 bucket' }];
  assert.equal(viaText(['r1', 'r2'], remotes), 'via Google Drive, S3 bucket');
  assert.equal(viaText(['gone'], remotes), null);
  assert.equal(viaText([], remotes), null);
});

test('only https addresses of sane size and characters can be opened', () => {
  assert.equal(isOpenableUrl('https://accounts.example.com/o?x=1&y=%20'), true);
  assert.equal(isOpenableUrl('HTTPS://example.com'), true);
  for (const url of ['', 'https://', 'http://x.com', 'file:///x', 'javascript:1', 'https://a b', 'https://a"b', "https://a'b", 'https://a\nb', ' https://a.com']) {
    assert.equal(isOpenableUrl(url), false, url);
  }
  assert.equal(isOpenableUrl(`https://e.com/${'a'.repeat(4096 - 14)}`), true);
  assert.equal(isOpenableUrl(`https://e.com/${'a'.repeat(4096 - 13)}`), false);
});

test('the countdown counts down to zero and then says expired', () => {
  assert.deepEqual(countdown(new Date(NOW + 4 * 60_000 + 5_000).toISOString(), NOW), { text: '4:05', expired: false });
  assert.deepEqual(countdown(new Date(NOW + 9_000).toISOString(), NOW), { text: '0:09', expired: false });
  assert.deepEqual(countdown(new Date(NOW - 1).toISOString(), NOW), { text: '0:00', expired: true });
});
