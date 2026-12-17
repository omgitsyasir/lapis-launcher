// The calls core has only from 0.1.0-beta.12. Until that pin they are refused here and nothing
// is invoked; the window reads `lapis.needsCore` as "not yet".

import { NEEDS_CORE } from './pending-actions-logic.ts';
import type { EngineError } from './types';

export { NEEDS_CORE };

export const BETA12_VERSION = '0.1.0-beta.12';

export const BETA12_ONLY = [
  'setStoreId',
  'storeIds',
  'planStoreIdMigration',
  'migrateStoreId',
  'friends',
  'createInvite',
  'invites',
  'cancelInvite',
  'acceptInvite',
  'acceptFriend',
  'removeFriend',
  'blockFriend',
  'unblockFriend',
  'setFriendNickname',
  'storeIdCollisions',
  'friendSettings',
  'setFriendSettings',
] as const;

export const needsBeta12 = (): Promise<never> =>
  Promise.reject({
    code: NEEDS_CORE,
    message: 'This needs a newer Lapis core.',
    data: { needs: BETA12_VERSION },
  } satisfies EngineError);

/** `api` with its beta.12-only methods refused; every other member is the same. */
export function gateBeta12<T extends object>(api: T): T {
  const gated = { ...api } as Record<string, unknown>;
  for (const name of BETA12_ONLY) if (name in gated) gated[name] = needsBeta12;
  return gated as T;
}
