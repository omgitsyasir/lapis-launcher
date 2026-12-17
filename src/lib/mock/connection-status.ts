// The mock daemon's connection status. Documentation-range addresses only (203.0.113.x, 2001:db8::).
// URL flags are read once at load, like discord-config.ts: `nat=upnp|stun|none` (default upnp) and
// `ipv6=available|unavailable`. Without `ipv6`, only the upnp network has IPv6, so the other two
// show a router that gives no direct route.

import type { ConnectionSettings, ConnectionStatus, NatMapping } from '../connection-types';

export type MockNat = 'upnp' | 'stun' | 'none';
export interface MockFlags {
  nat: MockNat;
  ipv6: 'available' | 'unavailable';
}

export const MOCK_PORT = 31337;
const INTERNAL = `192.168.1.20:${MOCK_PORT}`;
const EXTERNAL = `203.0.113.7:${MOCK_PORT}`;
const STUN_LEARNT = '203.0.113.7:54021';
const V6_ADDRESS = '2001:db8::20';
const HOUR_MS = 3_600_000;

export function readMockFlags(search = typeof window === 'undefined' ? '' : window.location.search): MockFlags {
  const params = new URLSearchParams(search);
  const asked = params.get('nat');
  const nat: MockNat = asked === 'stun' || asked === 'none' ? asked : 'upnp';
  const v6 = params.get('ipv6');
  const ipv6 = v6 === 'available' || v6 === 'unavailable' ? v6 : nat === 'upnp' ? 'available' : 'unavailable';
  return { nat, ipv6 };
}

export const MOCK_FLAGS: MockFlags = readMockFlags();

function mappings(): NatMapping[] {
  const expiresAt = new Date(Date.now() + HOUR_MS).toISOString();
  // A real daemon can list one address under two methods (STUN and NAT-PMP), as here.
  const stun: NatMapping = {
    method: 'stun', protocol: 'udp', internal: INTERNAL, external: EXTERNAL, expiresAt: null,
  };
  return [stun, ...['udp', 'tcp'].map((protocol) => ({
    method: 'upnp', protocol, internal: INTERNAL, external: EXTERNAL, expiresAt,
  }))];
}

/**
 * The status of a daemon that was started with `applied`. `saved` is what the person has saved
 * since: only the help toggles are live, so only they come from it.
 */
export function buildMockStatus(
  applied: ConnectionSettings,
  saved: ConnectionSettings,
  flags: MockFlags,
  restartNeeded: boolean,
): ConnectionStatus {
  const v6On = applied.ipv6;
  const listening = v6On && flags.ipv6 === 'available';
  const listen = [`quic://0.0.0.0:${MOCK_PORT}`, `tcp://0.0.0.0:${MOCK_PORT}`];
  if (listening) listen.push(`quic://[::]:${MOCK_PORT}`, `tcp://[::]:${MOCK_PORT}`);
  const learnt = flags.nat === 'stun' && applied.stunServers.length > 0;
  return {
    running: true,
    listen,
    externalAddresses: flags.nat === 'upnp' ? [EXTERNAL] : learnt ? [STUN_LEARNT] : [],
    natMappings: flags.nat === 'upnp' ? mappings() : [],
    relay: applied.relays[0] ?? null,
    globalDiscovery: applied.discoveryServers.map((url) => ({
      url, announce: true, lookup: true, lastAnnounce: new Date().toISOString(), error: null,
    })),
    lanDiscovery: true,
    ipv6: {
      setting: v6On,
      state: !v6On ? 'off' : listening ? 'listening' : 'unavailable',
      reason: v6On && !listening ? 'no-address' : null,
      address: listening ? V6_ADDRESS : null,
    },
    listenErrors: [],
    restartNeeded,
    helping: { devices: saved.helpDevices, friends: saved.helpDevices && saved.helpFriends },
  };
}

export function stoppedMockStatus(saved: ConnectionSettings): ConnectionStatus {
  return {
    running: false, listen: [], externalAddresses: [], natMappings: [], relay: null,
    globalDiscovery: [], lanDiscovery: false,
    ipv6: { setting: saved.ipv6, state: 'off', reason: null, address: null },
    listenErrors: [], restartNeeded: false,
    helping: { devices: saved.helpDevices, friends: saved.helpDevices && saved.helpFriends },
  };
}
