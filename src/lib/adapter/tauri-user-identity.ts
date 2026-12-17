// The live user identity: one command per call. Passphrases, kits and join codes go straight to
// the engine; nothing here keeps or logs one. The store-id calls wait for core 0.1.0-beta.12.

import { invoke } from '@tauri-apps/api/core';

import { decode, encode } from '../base64url.ts';
import { needsBeta12 } from '../core-gate.ts';
import type { MyDocuments } from '../profile-types';
import type { SyncStatus } from '../sync-types';
import type { IdentityState, UserIdentityApi } from '../user-identity-types';
import { toMyDocuments, withoutNulls } from './tauri-documents-map.ts';

/** The window reads this code as "feature off". */
export const IDENTITY_UNAVAILABLE = 'identity.unavailable';

/** A device's `lastSeenAt` and `lastSyncAt` may be null. */
const identityState = async (command: string, args?: Record<string, unknown>): Promise<IdentityState> =>
  withoutNulls(await invoke<IdentityState>(command, args));

/** `set_profile` replaces the whole profile, so the status text and accent are sent back. */
async function setProfileName(displayName: string): Promise<void> {
  const { profile } = toMyDocuments(await invoke<MyDocuments>('my_documents'));
  await invoke('set_profile', {
    input: { displayName, statusText: profile?.statusText, accent: profile?.accent },
  });
}

export const tauriUserIdentity: UserIdentityApi = {
  userIdentity: () => identityState('user_identity'),
  createIdentity: () => identityState('create_identity'),
  beginJoin: () => invoke('begin_join'),
  completeJoin: (requestId) => identityState('complete_join', { requestId }),
  cancelJoin: (requestId) => invoke('reject_join', { requestId }),
  restoreIdentity: (kit, passphrase) =>
    identityState('restore_identity', { kit: typeof kit === 'string' ? kit : encode(kit), passphrase }),
  exportRecoveryKit: async (passphrase) => {
    const kit = await invoke<{ bytes: string; text: string }>('export_recovery_kit', { passphrase });
    return { bytes: decode(kit.bytes), text: kit.text };
  },
  setProfileName,
  setStoreId: needsBeta12,
  setStoreIdentity: (input) => invoke('set_store_identity', { input }),
  // Core has no friends dataset, so no row for it is reported.
  initialSyncStatus: async () => {
    const { initialPullDone } = await invoke<SyncStatus>('sync_status');
    return (['identity', 'library', 'saves'] as const).map((dataset) => ({
      dataset,
      done: initialPullDone?.[dataset] === true,
    }));
  },
  approveJoin: (requestId, code) => invoke('approve_join', { requestId, code }),
  rejectJoin: (requestId) => invoke('reject_join', { requestId }),
  joinRequests: () => invoke('join_requests'),
  storeIds: needsBeta12,
  planStoreIdMigration: needsBeta12,
  migrateStoreId: needsBeta12,
};
