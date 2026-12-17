import type { ConnectionApi, ConnectionSettings, ConnectionStatus } from '../connection-types';
import { MOCK_DEFAULT_RELAY_BYTES_PER_SEC, MOCK_DEFAULT_STUN_SERVERS } from '../mock/connection-defaults.ts';

export function mockConnectionDefaults(): ConnectionSettings {
  return {
    stunServers: [...MOCK_DEFAULT_STUN_SERVERS],
    ipv6: true,
    helpDevices: false,
    helpFriends: false,
    relayMaxBytesPerSec: MOCK_DEFAULT_RELAY_BYTES_PER_SEC,
    discoveryServers: [],
    relays: [],
  };
}

function stoppedStatus(settings: ConnectionSettings): ConnectionStatus {
  return {
    running: false,
    listen: [],
    externalAddresses: [],
    natMappings: [],
    relay: null,
    globalDiscovery: [],
    lanDiscovery: false,
    ipv6: { setting: settings.ipv6, state: 'off', reason: null, address: null },
    listenErrors: [],
    restartNeeded: false,
    helping: { devices: settings.helpDevices, friends: settings.helpDevices && settings.helpFriends },
  };
}

/** A stub: settings are kept in memory and the status is always "not running" (plan 02b makes it real). */
export function createMockConnection(): ConnectionApi {
  let settings = mockConnectionDefaults();
  return {
    p2pConnectionSettings: async () => ({ settings: structuredClone(settings), defaults: mockConnectionDefaults() }),
    p2pConnectionSetSettings: async (next) => {
      settings = structuredClone(next);
      return { settings: structuredClone(settings), restartNeeded: false };
    },
    p2pConnectionStatus: async () => stoppedStatus(settings),
    p2pConnectionRestart: async () => undefined,
  };
}
