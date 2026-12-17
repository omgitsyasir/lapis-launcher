// A join across a restart: only the request id and its expiry are kept (never the code or the
// join key), then the fact that the identity came from a join until its store id is compared.

import type { IdentityState, JoinRequest, UserIdentityApi } from './user-identity-types';

export const PENDING_KEY = 'lapis.p9.joinPending';
export const SETTLING_KEY = 'lapis.p9.joinSettling';
export const JOIN_LOST_TEXT = 'Your earlier request is no longer waiting. Start again for a new code.';

export type JoinStorage = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;
export type PendingJoin = Pick<JoinRequest, 'requestId' | 'expiresAtMs'>;

function read(storage: JoinStorage, key: string): Record<string, unknown> | null {
  try {
    const value: unknown = JSON.parse(storage.getItem(key) ?? 'null');
    return typeof value === 'object' && value !== null ? (value as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

/** Private mode or a full disk: the marker lasts no longer than the window. */
function write(storage: JoinStorage, key: string, value: object): void {
  try {
    storage.setItem(key, JSON.stringify(value));
  } catch {
    // Nothing to do: a restart then forgets the join.
  }
}

function drop(storage: JoinStorage, key: string): void {
  try {
    storage.removeItem(key);
  } catch {
    // As above.
  }
}

export function rememberJoin(storage: JoinStorage, { requestId, expiresAtMs }: PendingJoin): void {
  write(storage, PENDING_KEY, { requestId, expiresAtMs });
}

export function pendingJoin(storage: JoinStorage): PendingJoin | null {
  const { requestId, expiresAtMs } = read(storage, PENDING_KEY) ?? {};
  return typeof requestId === 'string' && typeof expiresAtMs === 'number' ? { requestId, expiresAtMs } : null;
}

/** Cancelled or run out. */
export const forgetJoin = (storage: JoinStorage): void => drop(storage, PENDING_KEY);

/** The identity turned ready from a join: the request is over, the comparison is still to come. */
export function joinArrived(storage: JoinStorage, userId: string): void {
  forgetJoin(storage);
  write(storage, SETTLING_KEY, { userId });
}

export const isSettling = (storage: JoinStorage, userId: string): boolean =>
  read(storage, SETTLING_KEY)?.userId === userId;

export const clearSettling = (storage: JoinStorage): void => drop(storage, SETTLING_KEY);

export type Resumed = { kind: 'idle' } | { kind: 'ready'; state: IdentityState } | { kind: 'lost' };

/**
 * After a restart with no identity yet: asks once whether the grant for the pending request has
 * arrived. The code is gone, so anything else means a new request.
 */
export async function resumeJoin(
  api: Pick<UserIdentityApi, 'completeJoin'>,
  storage: JoinStorage,
  now: number,
): Promise<Resumed> {
  const pending = pendingJoin(storage);
  if (!pending) return { kind: 'idle' };
  if (pending.expiresAtMs > now) {
    try {
      const state = await api.completeJoin(pending.requestId);
      if (state.state === 'ready') {
        joinArrived(storage, state.userId);
        return { kind: 'ready', state };
      }
    } catch {
      // Stale, expired or a bad grant: all mean start again.
    }
  }
  forgetJoin(storage);
  return { kind: 'lost' };
}
