import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createMockConnection } from '../../src/lib/adapter/mock-connection.ts';
import { readMockFlags } from '../../src/lib/mock/connection-status.ts';

function setup(search = '', running = true) {
  const state = { running };
  const mock = createMockConnection({ running: () => state.running, flags: readMockFlags(search), restartMs: 5 });
  return { ...mock, state };
}

test('defaults: three STUN servers, IPv6 on, nothing helping, 1 MB/s, no advanced servers', async () => {
  const { api } = setup();
  const { settings, defaults } = await api.p2pConnectionSettings();
  assert.deepEqual(settings, defaults);
  assert.equal(settings.stunServers.length, 3);
  assert.equal(settings.ipv6, true);
  assert.equal(settings.helpDevices, false);
  assert.equal(settings.helpFriends, false);
  assert.equal(settings.relayMaxBytesPerSec, 1_000_000);
  assert.deepEqual([settings.discoveryServers, settings.relays], [[], []]);
});

test('stopped daemon is running false and still saves', async () => {
  const { api } = setup('', false);
  assert.equal((await api.p2pConnectionStatus()).running, false);
  const view = await api.p2pConnectionSettings();
  const out = await api.p2pConnectionSetSettings({ ...view.settings, stunServers: [] });
  assert.equal(out.restartNeeded, false);
  assert.deepEqual((await api.p2pConnectionSettings()).settings.stunServers, []);
});

test('default flags: STUN and UPnP mappings of one address, four listeners, IPv6 listening', async () => {
  const status = await setup().api.p2pConnectionStatus();
  assert.equal(status.listen.length, 4);
  // Same protocol and address under two methods, as a real daemon reports (the page must render it).
  assert.deepEqual(status.natMappings.map((m) => [m.method, m.protocol, m.external]), [
    ['stun', 'udp', '203.0.113.7:31337'],
    ['upnp', 'udp', '203.0.113.7:31337'],
    ['upnp', 'tcp', '203.0.113.7:31337'],
  ]);
  assert.deepEqual(status.externalAddresses, ['203.0.113.7:31337']);
  assert.deepEqual(status.ipv6, { setting: true, state: 'listening', reason: null, address: '2001:db8::20' });
  assert.equal(status.relay, null);
});

test('ipv6=unavailable: no [::] listeners and the no-address reason', async () => {
  const status = await setup('?ipv6=unavailable').api.p2pConnectionStatus();
  assert.equal(status.listen.filter((a) => a.includes('[::]')).length, 0);
  assert.equal(status.ipv6.state, 'unavailable');
  assert.equal(status.ipv6.reason, 'no-address');
  assert.equal(status.ipv6.address, null);
  assert.equal(status.natMappings.length, 3);
});

test('nat=stun: no mappings, one STUN-learnt address; nat=none: nothing', async () => {
  const stun = await setup('?nat=stun').api.p2pConnectionStatus();
  assert.equal(stun.natMappings.length, 0);
  assert.deepEqual(stun.externalAddresses, ['203.0.113.7:54021']);
  const none = await setup('?nat=none').api.p2pConnectionStatus();
  assert.deepEqual([none.natMappings.length, none.externalAddresses.length], [0, 0]);
});

test('an invalid entry is refused with the code and nothing is saved', async () => {
  const { api } = setup();
  const view = await api.p2pConnectionSettings();
  await assert.rejects(
    api.p2pConnectionSetSettings({ ...view.settings, stunServers: ['stun.example.net'] }),
    (error: { code: string; message: string }) => error.code === 'p2p.connection-invalid' && error.message.includes('stun.example.net'),
  );
  await assert.rejects(
    api.p2pConnectionSetSettings({ ...view.settings, relays: ['relay://relay.example.net:22067/?token=hunter2-secret'] }),
    (error: { code: string; message: string }) => error.code === 'p2p.connection-invalid' && !error.message.includes('hunter2'),
  );
  assert.deepEqual((await api.p2pConnectionSettings()).settings, view.settings);
});

test('restartNeeded is set by a STUN change and cleared by restart; stun=empty drops the learnt address', async () => {
  const { api } = setup('?nat=stun');
  const view = await api.p2pConnectionSettings();
  const out = await api.p2pConnectionSetSettings({ ...view.settings, stunServers: [] });
  assert.equal(out.restartNeeded, true);
  const before = await api.p2pConnectionStatus();
  assert.equal(before.restartNeeded, true);
  assert.equal(before.externalAddresses.length, 1);
  await api.p2pConnectionRestart();
  const after = await api.p2pConnectionStatus();
  assert.equal(after.restartNeeded, false);
  assert.deepEqual(after.externalAddresses, []);
});

test('turning IPv6 off needs a restart, then shows off with no [::] listeners', async () => {
  const { api } = setup();
  const view = await api.p2pConnectionSettings();
  assert.equal((await api.p2pConnectionSetSettings({ ...view.settings, ipv6: false })).restartNeeded, true);
  await api.p2pConnectionRestart();
  const status = await api.p2pConnectionStatus();
  assert.equal(status.ipv6.state, 'off');
  assert.equal(status.listen.filter((a) => a.includes('[::]')).length, 0);
});

test('the help toggles and the cap apply live, with no restart', async () => {
  const { api } = setup();
  const view = await api.p2pConnectionSettings();
  const out = await api.p2pConnectionSetSettings({ ...view.settings, helpDevices: true, relayMaxBytesPerSec: 0 });
  assert.equal(out.restartNeeded, false);
  const status = await api.p2pConnectionStatus();
  assert.deepEqual(status.helping, { devices: true, friends: false });
  assert.equal(status.restartNeeded, false);
});

test('the nested toggle is kept when the parent goes off and on', async () => {
  const { api } = setup();
  const base = (await api.p2pConnectionSettings()).settings;
  await api.p2pConnectionSetSettings({ ...base, helpDevices: true, helpFriends: true });
  assert.deepEqual((await api.p2pConnectionStatus()).helping, { devices: true, friends: true });
  const off = await api.p2pConnectionSetSettings({ ...base, helpDevices: false, helpFriends: true });
  assert.equal(off.settings.helpFriends, true);
  assert.deepEqual((await api.p2pConnectionStatus()).helping, { devices: false, friends: false });
  await api.p2pConnectionSetSettings({ ...base, helpDevices: true, helpFriends: true });
  assert.deepEqual((await api.p2pConnectionStatus()).helping, { devices: true, friends: true });
});

test('saving and restarting emit connectionChanged to listeners', async () => {
  const { api, listen } = setup();
  const seen: string[] = [];
  const stop = listen((event) => seen.push(event.type));
  await api.p2pConnectionSetSettings((await api.p2pConnectionSettings()).settings);
  await api.p2pConnectionRestart();
  await new Promise((done) => setTimeout(done, 10));
  assert.deepEqual(seen, ['connectionChanged', 'connectionChanged']);
  stop();
});
