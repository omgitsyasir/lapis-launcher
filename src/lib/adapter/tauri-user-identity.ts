// The live user identity: one command per call. The store-id calls wait for core 0.1.0-beta.12.

import { invoke } from '@tauri-apps/api/core';

import { needsBeta12 } from '../core-gate.ts';
import type { MyDocuments } from '../profile-types';
import type { IdentityState, UserIdentityApi } from '../user-identity-types';
import { toMyDocuments, withoutNulls } from './tauri-documents-map.ts';

/** The window reads this code as "feature off". */
export const IDENTITY_UNAVAILABLE = 'identity.unavailable';

/** Null fields are left out. */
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
  setProfileName,
  setStoreId: needsBeta12,
  setStoreIdentity: (input) => invoke('set_store_identity', { input }),
  storeIds: needsBeta12,
  planStoreIdMigration: needsBeta12,
  migrateStoreId: needsBeta12,
};
