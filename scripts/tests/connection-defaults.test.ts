// Drift guard: the mock's copy of the Rust defaults must match connection_settings.rs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { createMockConnection } from '../../src/lib/adapter/mock-connection.ts';
import {
  MOCK_DEFAULT_RELAY_BYTES_PER_SEC,
  MOCK_DEFAULT_STUN_SERVERS,
} from '../../src/lib/mock/connection-defaults.ts';

const rust = readFileSync(new URL('../../src-tauri/src/p2p/connection_settings.rs', import.meta.url), 'utf8');
const entries = JSON.parse(
  readFileSync(new URL('./fixtures/connection-entries.json', import.meta.url), 'utf8'),
) as Record<string, { valid: string[]; invalid: string[] }>;

function rustStunServers(): string[] {
  const block = /DEFAULT_STUN_SERVERS: \[&str; \d+\] = \[([^\]]*)\]/.exec(rust);
  assert.ok(block, 'DEFAULT_STUN_SERVERS not found in connection_settings.rs');
  return [...block[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
}

function rustRelayCap(): number {
  const found = /DEFAULT_RELAY_BYTES_PER_SEC: u64 = ([0-9_]+);/.exec(rust);
  assert.ok(found, 'DEFAULT_RELAY_BYTES_PER_SEC not found in connection_settings.rs');
  return Number(found[1].replaceAll('_', ''));
}

test('the mock STUN list equals the Rust one', () => {
  assert.deepEqual(MOCK_DEFAULT_STUN_SERVERS, rustStunServers());
});

test('the mock relay cap equals the Rust one', () => {
  assert.equal(MOCK_DEFAULT_RELAY_BYTES_PER_SEC, rustRelayCap());
});

test('the mock starts at the defaults and keeps what is saved', async () => {
  const { api } = createMockConnection({ running: () => false, restartMs: 1 });
  const view = await api.p2pConnectionSettings();
  assert.deepEqual(view.settings, view.defaults);
  assert.equal(view.settings.ipv6, true);
  assert.equal(view.settings.helpDevices, false);
  assert.equal(view.settings.helpFriends, false);
  const saved = await api.p2pConnectionSetSettings({ ...view.settings, stunServers: [] });
  assert.deepEqual(saved.settings.stunServers, []);
  assert.equal((await api.p2pConnectionSettings()).settings.stunServers.length, 0);
  assert.equal((await api.p2pConnectionStatus()).running, false);
  await api.p2pConnectionRestart();
});

test('the shared entry fixture is big enough for both validators', () => {
  for (const kind of ['stun', 'discovery', 'relays']) {
    assert.ok(entries[kind].valid.length >= 6, `${kind} valid`);
    assert.ok(entries[kind].invalid.length >= 10, `${kind} invalid`);
  }
});
