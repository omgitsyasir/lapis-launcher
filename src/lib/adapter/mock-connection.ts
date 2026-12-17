// The mock of the connection commands: settings kept in memory (never localStorage), validated with
// the same rules as the Rust command, and a status that follows what the mock daemon was started with.

import {
  MAX_ENTRIES, checkDiscovery, checkRelay, checkStun, listProblem, normalizeList, sameList, type EntryCheck,
} from '../connection-logic.ts';
import type { ConnectionApi, ConnectionSettings, ConnectionStatus } from '../connection-types';
import { MOCK_DEFAULT_RELAY_BYTES_PER_SEC, MOCK_DEFAULT_STUN_SERVERS } from '../mock/connection-defaults.ts';
import { MOCK_FLAGS, buildMockStatus, stoppedMockStatus, type MockFlags } from '../mock/connection-status.ts';
import type { P2pEvent } from '../p2p-types';
import type { EngineError } from '../types';

const RESTART_MS = 800;
const MAX_CAP = 1_000_000_000;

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

export interface MockConnectionHost {
  /** Whether the mock peer-to-peer daemon is running. */
  running: () => boolean;
  flags?: MockFlags;
  restartMs?: number;
}

function invalid(message: string): never {
  throw { code: 'p2p.connection-invalid', message } satisfies EngineError;
}

function cleanList(kind: string, list: string[], check: EntryCheck): string[] {
  const problem = listProblem(list, check);
  if (problem) invalid(problem.startsWith('At most') ? `At most ${MAX_ENTRIES} entries are allowed for ${kind}.` : `${kind} ${problem}`);
  return normalizeList(list);
}

/** Trims and de-duplicates every list; the first problem is thrown as `p2p.connection-invalid`. */
export function validateSettings(settings: ConnectionSettings): ConnectionSettings {
  const cap = settings.relayMaxBytesPerSec;
  if (!Number.isInteger(cap) || cap < 0 || cap > MAX_CAP) {
    invalid(`The relay cap ${cap} is too high: use 0 (unlimited) or 1 to ${MAX_CAP} bytes per second.`);
  }
  return {
    ...settings,
    stunServers: cleanList('STUN servers', settings.stunServers, checkStun),
    discoveryServers: cleanList('Discovery servers', settings.discoveryServers, checkDiscovery),
    relays: cleanList('Relays', settings.relays, checkRelay),
  };
}

/** Only these need the daemon to restart; the help toggles and the cap apply live. */
function needsRestart(applied: ConnectionSettings, saved: ConnectionSettings): boolean {
  return (
    applied.ipv6 !== saved.ipv6 ||
    !sameList(applied.stunServers, saved.stunServers) ||
    !sameList(applied.discoveryServers, saved.discoveryServers) ||
    !sameList(applied.relays, saved.relays)
  );
}

export function createMockConnection(host: MockConnectionHost): {
  api: ConnectionApi;
  /** `connectionChanged` goes to the same handlers the P2P stream has. */
  listen: (handler: (event: P2pEvent) => void) => () => void;
} {
  const flags = host.flags ?? MOCK_FLAGS;
  const handlers = new Set<(event: P2pEvent) => void>();
  let saved = mockConnectionDefaults();
  // What the daemon was started with. It follows `saved` while the daemon is off.
  let applied = mockConnectionDefaults();

  const emit = () =>
    setTimeout(() => handlers.forEach((handler) => handler({ type: 'connectionChanged' })), 0);
  const settle = () => {
    if (!host.running()) applied = structuredClone(saved);
  };
  const pending = () => host.running() && needsRestart(applied, saved);

  const api: ConnectionApi = {
    p2pConnectionSettings: async () => ({ settings: structuredClone(saved), defaults: mockConnectionDefaults() }),
    p2pConnectionSetSettings: async (next) => {
      saved = validateSettings(next);
      settle();
      emit();
      return { settings: structuredClone(saved), restartNeeded: pending() };
    },
    p2pConnectionStatus: async (): Promise<ConnectionStatus> => {
      settle();
      return host.running() ? buildMockStatus(applied, saved, flags, pending()) : stoppedMockStatus(saved);
    },
    p2pConnectionRestart: async () => {
      await new Promise((done) => setTimeout(done, host.restartMs ?? RESTART_MS));
      applied = structuredClone(saved);
      emit();
    },
  };
  return {
    api,
    listen: (handler) => {
      handlers.add(handler);
      return () => void handlers.delete(handler);
    },
  };
}
