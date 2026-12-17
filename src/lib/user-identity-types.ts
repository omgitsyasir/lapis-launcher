// The P9 user identity: the engine's wire shapes (contract p9-identity-friends.md) and the
// adapter interface. Not the emulator's Steam identity (`Identity` in play-types.ts).

import type { MigrationPlan, MigrationReport } from './store-id-migration-types';
import type { DeviceDto } from './sync-types';

/** Core's `DeviceDto`, its null times left out: a device with a live certificate. */
export type UserDevice = Omit<DeviceDto, 'lastSeenAt' | 'lastSyncAt'> & {
  lastSeenAt?: string;
  lastSyncAt?: string;
};

export type IdentityState =
  | { state: 'none' }
  | {
      state: 'ready';
      userId: string;
      /** The first 4 characters of the user id, upper-case: "7Q4K". */
      fingerprint: string;
      createdAt: string;
      deviceId: string;
      devices: UserDevice[];
    };

/** What a joining device shows and waits on. `code` is shown only here, never to the approver. */
export interface JoinRequest {
  requestId: string;
  deviceId: string;
  joinKey: string;
  /** Ten Base32 characters, `XXXXX-XXXXX`. */
  code: string;
  name: string;
  os: string;
  createdAtMs: number;
  expiresAtMs: number;
}

/** An open request on a ready device (core `join_requests()`): no code, times in epoch ms. */
export interface JoinRequestSummary {
  requestId: string;
  deviceId: string;
  name: string;
  os: string;
  createdAtMs: number;
  expiresAtMs: number;
}

export interface RecoveryKit {
  bytes: number[];
  text: string;
}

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

export type InitialDataset = 'identity' | 'library' | 'saves' | 'friends';

export interface InitialSyncStatus {
  dataset: InitialDataset;
  done: boolean;
}

export interface UserIdentityApi {
  /** Core `identity()`. `{state: 'none'}` until the user chooses a path. */
  userIdentity(): Promise<IdentityState>;
  /** Core `create_identity()`: "I'm new". Fails with `identity.exists` when already ready. */
  createIdentity(): Promise<IdentityState>;
  /** Core `begin_join()`: writes a request to the join mailbox; the result carries the code to show. */
  beginJoin(): Promise<JoinRequest>;
  /** Core `complete_join(request_id)`: completes a join on demand (`identity.joinExpired`, `identity.badGrant`). */
  completeJoin(requestId: string): Promise<IdentityState>;
  /** Core `reject_join(request_id)`: the joiner withdraws its own request. */
  cancelJoin(requestId: string): Promise<void>;
  /** Core `restore_identity(kit, passphrase)`; `kit` is the text or the bytes. `identity.badKit` for either fault. */
  restoreIdentity(kit: string | number[], passphrase: string): Promise<IdentityState>;
  /** Core `export_recovery_kit(passphrase)`. */
  exportRecoveryKit(passphrase: string): Promise<RecoveryKit>;
  /** The displayName part of core `set_profile`. */
  setProfileName(displayName: string): Promise<void>;
  /** Core `set_store_id(namespace, id)`. */
  setStoreId(namespace: string, id: string): Promise<void>;
  /** Core `set_store_identity(StoreIdentity)`. */
  setStoreIdentity(input: StoreIdentityInput): Promise<void>;
  /** Which datasets of a fresh join have arrived; live, core has none for `friends`. */
  initialSyncStatus(): Promise<InitialSyncStatus[]>;
  /**
   * Core `approve_join(request_id, code)`. Errors: `join.codeMismatch` (first wrong code),
   * `join.cancelled` with `data.reason: 'codeMismatch'` (second; the request is gone), `join.stale`,
   * `identity.joinExpired`, `identity.none`.
   */
  approveJoin(requestId: string, code: string): Promise<void>;
  /** Core `reject_join(request_id)`: "Not me". */
  rejectJoin(requestId: string): Promise<void>;
  /** Core `join_requests()`: the open requests, each without its code. */
  joinRequests(): Promise<JoinRequestSummary[]>;
  /** Core `store_ids()`: the user's synced store ids; the migration compares against them. */
  storeIds(): Promise<UserStoreIds>;
  /** Core `plan_store_id_migration(namespace, old, new)`. An empty `games` means nothing moves. */
  planStoreIdMigration(namespace: string, oldId: string, newId: string): Promise<MigrationPlan>;
  /**
   * Core `migrate_store_id(namespace, old, new)`; calling it again resumes. Errors:
   * `migration.gameRunning` (`data.gameIds`), `migration.failed` (`data.report`).
   */
  migrateStoreId(namespace: string, oldId: string, newId: string): Promise<MigrationReport>;
}
