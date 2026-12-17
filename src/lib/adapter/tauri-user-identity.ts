// The live user identity: not wired yet. Every call refuses until core P9-core-01 is pinned,
// and the window reads `identity.unavailable` as "feature off".

import type { EngineError } from '../types';
import type { UserIdentityApi } from '../user-identity-types';

export const IDENTITY_UNAVAILABLE = 'identity.unavailable';

export const unavailable = (): Promise<never> =>
  Promise.reject({
    code: IDENTITY_UNAVAILABLE,
    message: 'This version of Lapis has no user identity yet.',
  } satisfies EngineError);

export const tauriUserIdentity: UserIdentityApi = {
  userIdentity: unavailable,
  createIdentity: unavailable,
  beginJoin: unavailable,
  completeJoin: unavailable,
  cancelJoin: unavailable,
  restoreIdentity: unavailable,
  exportRecoveryKit: unavailable,
  setProfileName: unavailable,
  setStoreId: unavailable,
  setStoreIdentity: unavailable,
  initialSyncStatus: unavailable,
  approveJoin: unavailable,
  rejectJoin: unavailable,
  joinRequests: unavailable,
  storeIds: unavailable,
  planStoreIdMigration: unavailable,
  migrateStoreId: unavailable,
};
