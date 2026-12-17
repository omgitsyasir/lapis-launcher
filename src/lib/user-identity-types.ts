// The P9 user identity: the engine's wire shapes (contract p9-identity-friends.md) and the
// adapter interface. Not the emulator's Steam identity (`Identity` in play-types.ts).

import type { MigrationPlan, MigrationReport } from './store-id-migration-types';

export type IdentityState =
  | { state: 'none' }
  | {
      state: 'ready';
      userId: string;
      /** The first 4 characters of the user id, upper-case: "7Q4K". */
      fingerprint: string;
      createdAt: string;
      deviceId: string;
    };

export interface StoreIdEntry {
  namespace: string;
  id: string;
}

/** The per-user path values for save rules (`StoreIdentity` in core). */
export interface StoreIdentityInput {
  platform: string;
  userId: string;
  accountId?: string;
}

/** Core `store_ids()`: the user's synced store ids and the per-user path values built on them. */
export interface UserStoreIds {
  storeIds: StoreIdEntry[];
  storeIdentities: StoreIdentityInput[];
}

export interface UserIdentityApi {
  /** Core `identity()`. `{state: 'none'}` until the user chooses a path. */
  userIdentity(): Promise<IdentityState>;
  /** Core `create_identity()`: "I'm new". Fails with `identity.exists` when already ready. */
  createIdentity(): Promise<IdentityState>;
  /** The displayName part of core `set_profile`. */
  setProfileName(displayName: string): Promise<void>;
  /** Core `set_store_id(namespace, id)`. */
  setStoreId(namespace: string, id: string): Promise<void>;
  /** Core `set_store_identity(StoreIdentity)`. */
  setStoreIdentity(input: StoreIdentityInput): Promise<void>;
  /** Core `store_ids()`: the user's synced store ids; unused until the core can move saves. */
  storeIds(): Promise<UserStoreIds>;
  /** Core `plan_store_id_migration(namespace, old, new)`. An empty `games` means nothing moves. */
  planStoreIdMigration(namespace: string, oldId: string, newId: string): Promise<MigrationPlan>;
  /**
   * Core `migrate_store_id(namespace, old, new)`; calling it again resumes. Errors:
   * `migration.gameRunning` (`data.gameIds`), `migration.failed` (`data.report`).
   */
  migrateStoreId(namespace: string, oldId: string, newId: string): Promise<MigrationReport>;
}
