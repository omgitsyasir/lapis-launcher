import assert from 'node:assert/strict';
import { test } from 'node:test';
import { BEST_GUESS, firstListenPort, summarizeReachability } from '../../src/lib/connection-summary.ts';
import { mockConnectionDefaults } from '../../src/lib/adapter/mock-connection.ts';
import { buildMockStatus, readMockFlags, stoppedMockStatus } from '../../src/lib/mock/connection-status.ts';

const defaults = mockConnectionDefaults();
const none = { devices: false, friends: false };
const make = (search: string, stun = defaults.stunServers) =>
  summarizeReachability(
    buildMockStatus({ ...defaults, stunServers: stun }, defaults, readMockFlags(search), false),
    none,
    stun.length,
  );

test('stopped means off, with no reasons', () => {
  const out = summarizeReachability(stoppedMockStatus(defaults), none, 3);
  assert.deepEqual(out, { level: 'off', headline: 'Peer-to-peer is off', reasons: [], tips: [] });
});

test('a UPnP mapping is direct and names the port and method', () => {
  const out = make('');
  assert.equal(out.level, 'good');
  assert.equal(out.headline, 'Friends can connect straight to you');
  assert.ok(out.reasons.includes('Your router opened port 31337 (UPnP)'));
  assert.ok(out.reasons.includes('Friends on IPv6 can reach you directly'));
  assert.ok(out.tips.some((tip) => tip.includes('Help my devices connect')));
});

test('IPv6 unavailable keeps the UPnP verdict and adds the tip', () => {
  const out = make('?ipv6=unavailable');
  assert.equal(out.level, 'good');
  assert.ok(out.tips.includes('IPv6 is not available on this network'));
  assert.ok(!out.reasons.some((reason) => reason.includes('IPv6')));
});

test('a STUN-learnt address only is limited, with the port tip', () => {
  const out = make('?nat=stun');
  assert.equal(out.level, 'limited');
  assert.equal(out.headline, 'Friends can usually reach you');
  assert.ok(out.reasons[0].includes('another device or friend that is online'));
  assert.ok(out.tips.includes('Turn on UPnP or NAT-PMP in your router, or forward port 31337'));
});

test('no mapping and no address is none, and an empty STUN list says so', () => {
  const out = make('?nat=none', []);
  assert.equal(out.level, 'none');
  assert.equal(out.headline, 'Friends may not be able to reach you');
  assert.ok(out.reasons.includes('No STUN servers are set'));
  assert.ok(out.tips.includes('Add a STUN server'));
  const withStun = make('?nat=none');
  assert.ok(!withStun.reasons.includes('No STUN servers are set'));
});

test('a relay with no mapping is limited', () => {
  const status = buildMockStatus({ ...defaults, relays: ['relay://relay.example.net:22067/?id=A'] }, defaults, readMockFlags('?nat=none'), false);
  const out = summarizeReachability(status, none, 3);
  assert.equal(out.level, 'limited');
  assert.equal(out.headline, 'Friends can reach you through a relay');
});

test('tips are at most three and the helper tip goes once helping is on', () => {
  for (const search of ['', '?ipv6=unavailable', '?nat=stun', '?nat=none']) {
    assert.ok(make(search, []).tips.length <= 3, search);
  }
  const status = buildMockStatus(defaults, defaults, readMockFlags(''), false);
  const out = summarizeReachability(status, { devices: true, friends: false }, 3);
  assert.ok(!out.tips.some((tip) => tip.includes('Help my devices connect')));
});

test('no text names a router brand or claims certainty', () => {
  const words = /netgear|linksys|asus|tp-link|fritz|ubiquiti|huawei|guarantee|definitely|certainly|always|never|100%/i;
  for (const search of ['', '?ipv6=unavailable', '?nat=stun', '?nat=none']) {
    for (const stun of [defaults.stunServers, []]) {
      const out = make(search, stun);
      for (const text of [out.headline, ...out.reasons, ...out.tips]) assert.ok(!words.test(text), text);
    }
  }
  assert.ok(!words.test(BEST_GUESS));
  assert.ok(BEST_GUESS.includes('best guess'));
});

test('the first listen port is read from the first address with one', () => {
  assert.equal(firstListenPort(['quic://0.0.0.0:31337', 'tcp://[::]:22000']), '31337');
  assert.equal(firstListenPort([]), null);
});
