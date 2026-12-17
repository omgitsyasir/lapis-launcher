// The mock's approve-join side: a device "asks to join" a ready identity, and the code the
// approver types is the fixture code (never carried by `joinRequests` or the event).

import { FIXTURE_JOIN_CODE } from '../mock/identity-fixtures.ts';
import type { EngineError, EngineEvent } from '../types';
import type { JoinRequestSummary, UserIdentityApi } from '../user-identity-types';

export interface MockJoinApprovalOptions {
  emit: (event: EngineEvent) => void;
  isReady: () => boolean;
  /** One request arrives from the Steam Deck this long after load; null for none. */
  incomingMs: number | null;
  /** How long that request lives. */
  lifetimeMs: number;
  now?: () => number;
}

type ApprovalApi = Pick<UserIdentityApi, 'approveJoin' | 'rejectJoin' | 'joinRequests'>;

const fail = (code: string, message: string, data?: unknown): never => {
  throw { code, message, ...(data === undefined ? {} : { data }) } satisfies EngineError;
};

const squash = (text: string): string => text.replace(/[\s-]+/g, '').toUpperCase();

export const DEFAULT_INCOMING_MS = 2_000;

export function createMockJoinApproval(options: MockJoinApprovalOptions): {
  api: ApprovalApi;
  dispose: () => void;
} {
  const { emit, isReady, now = Date.now } = options;
  const open = new Map<string, JoinRequestSummary>();
  const wrong = new Map<string, number>();
  let timer: ReturnType<typeof setTimeout> | undefined;

  if (options.incomingMs !== null) {
    timer = setTimeout(() => {
      if (!isReady()) return;
      const createdAtMs = now();
      const request: JoinRequestSummary = {
        requestId: `incoming-${createdAtMs.toString(16)}`,
        deviceId: 'c1d2e3f4-0a1b-4c2d-8e3f-5a6b7c8d9e0f',
        name: 'Steam Deck',
        os: 'SteamOS',
        createdAtMs,
        expiresAtMs: createdAtMs + options.lifetimeMs,
      };
      open.set(request.requestId, request);
      emit({ type: 'joinRequested', requestId: request.requestId, deviceId: request.deviceId, name: request.name, os: request.os });
    }, options.incomingMs);
  }

  const drop = (requestId: string): void => {
    open.delete(requestId);
    wrong.delete(requestId);
  };

  const api: ApprovalApi = {
    joinRequests: async () => {
      if (!isReady()) return [];
      return [...open.values()].filter((request) => request.expiresAtMs > now()).map((request) => ({ ...request }));
    },
    approveJoin: async (requestId, code) => {
      if (!isReady()) fail('identity.none', 'Set up your identity first.');
      const request = open.get(requestId);
      if (!request) fail('join.stale', 'This request is no longer open.');
      if (request && request.expiresAtMs <= now()) {
        drop(requestId);
        fail('identity.joinExpired', 'This request expired.');
      }
      if (squash(code) === squash(FIXTURE_JOIN_CODE)) return drop(requestId);
      const misses = (wrong.get(requestId) ?? 0) + 1;
      wrong.set(requestId, misses);
      if (misses === 1) fail('join.codeMismatch', "That code doesn't match.");
      drop(requestId);
      fail('join.cancelled', 'This request was cancelled.', { reason: 'codeMismatch' });
    },
    rejectJoin: async (requestId) => drop(requestId),
  };

  return { api, dispose: () => clearTimeout(timer) };
}
