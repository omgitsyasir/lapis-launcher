// Sync, remotes and devices: the engine's DTOs as core v0.1.0-beta.9 serializes them, and the
// SyncApi the window calls. Secrets never appear here: `secretsSet` holds pointers only.

import type { LaunchAction } from './edit-types';
import type { ConfigSchema } from './extension-types';
import type { GameEntity } from './types';

export type Dataset =
  | 'library' | 'playtime' | 'achievements' | 'history' | 'configProfiles' | 'saves';

export type RemoteState = 'ok' | 'degraded' | 'offline' | 'authRequired' | 'locked' | 'error';

export type RemoteAction = 'authorize' | 'editConfig' | 'unlock' | 'create';

export interface RemoteStatus {
  state: RemoteState;
  /** A stable code such as `remote.offline`. */
  code?: string;
  action?: RemoteAction;
  message?: string;
  usedBytes?: number;
  quotaBytes?: number;
  /** Opaque to the launcher. */
  detail?: unknown;
}

/** One configured use of a `Remote` extension. */
export interface RemoteDto {
  remoteId: string;
  extensionId: string;
  name: string;
  datasets: Dataset[];
  /** The config without its secrets. */
  config: Record<string, unknown>;
  /** JSON pointers of the secrets in the keychain; never their values. */
  secretsSet: string[];
  secretStoreAvailable: boolean;
  status: RemoteStatus;
  lastSyncAt: string | null;
}

export type SyncStatusState = 'disabled' | 'idle' | 'syncing' | 'offline' | 'error';

export interface SyncStatus {
  state: SyncStatusState;
  deviceId: string;
  clock: string;
  pendingOps: number;
  lastSyncAt: string | null;
  conflicts: number;
  missingBlobs: number;
  /** Per dataset: its first full pull has finished on this device (core 0.1.0-beta.11). */
  initialPullDone?: Record<string, boolean>;
  remotes: RemoteDto[];
}

/** How a pass for one instance stands (events and pass reports). */
export type SyncEventState =
  | 'syncing' | 'synced' | 'idle' | 'offline' | 'error' | 'authRequired' | 'locked' | 'degraded';

export interface SyncEventError {
  code: string;
  message: string;
}

export interface RemotePassReport {
  remoteId: string;
  state: SyncEventState;
  pulled: number;
  pushed: number;
  applied: number;
  conflicts: string[];
  missingBlobs: number;
  error?: SyncEventError;
}

export interface SyncPassReport {
  remotes: RemotePassReport[];
}

export interface DeviceDto {
  deviceId: string;
  name: string;
  os: string;
  isThisDevice: boolean;
  lastSeenAt: string | null;
  lastSyncAt: string | null;
  /** The remote instances its ops came through. */
  via: string[];
}

export interface ConflictSide {
  side: 'local' | 'remote';
  saveId: string;
  deviceId: string;
  deviceName: string | null;
  savedAt: string;
  sizeBytes: number;
  playtimeSeconds: number | null;
}

export interface SyncConflict {
  id: string;
  dataset: Dataset;
  gameId: string;
  detectedAt: string;
  /** This device's head first. */
  sides: ConflictSide[];
}

export type ConflictChoice = 'keepLocal' | 'keepRemote' | 'keepBoth';

export interface ResolveResult {
  saveId: string;
}

/** A node of a game's save history, from any device. */
export interface SaveNode {
  saveId: string;
  parents: string[];
  deviceId: string;
  deviceName: string | null;
  savedAt: string;
  label: string | null;
  reason: string | null;
  sizeBytes: number;
  playtimeSeconds: number | null;
  conflict: boolean;
  isHead: boolean;
  headOf: string[];
  /** The manifest and every file are on this device. */
  blobsLocal: boolean;
}

/** A launch action another device wrote, waiting for this device's decision. */
export interface PendingAction {
  actionId: string;
  action: LaunchAction;
  fromDeviceId: string | null;
  fromDeviceName: string | null;
  reason: 'new' | 'changed';
}

export type ExtensionProcessState = 'starting' | 'running' | 'backoff' | 'failed' | 'stopped';

export interface ExtensionProcess {
  id: string;
  kind: 'Remote' | 'Service';
  state: ExtensionProcessState;
  restarts: number;
  message?: string;
}

/** Which OAuth providers this build has a client id for; never the ids. */
export interface OAuthProviders {
  gdrive: boolean;
  onedrive: boolean;
  dropbox: boolean;
}

/** What a `Remote` extension's manifest says about its instances (its `remote` section). */
export interface RemoteSchema {
  /** What one instance is configured with: the config-schema subset the settings form reads. */
  instanceSchema: ConfigSchema;
  /** The datasets it can carry; absent for all of them. */
  datasets?: Dataset[];
  /** The most instances; absent for no limit. */
  maxInstances?: number;
}

/** `GameEntity.sync`, derived by the engine. */
export interface GameSync {
  state: 'notSynced' | 'synced' | 'pending' | 'syncing' | 'conflict';
  lastSyncedAt?: string;
  pendingOps: number;
}

/** The methods `remoteCall` accepts; anything else is refused with `extension.callNotAllowed`. */
export type RemoteMethod = 'authorize' | 'test' | 'unlock' | 'lock' | 'status';

export interface SyncApi {
  syncStatus(): Promise<SyncStatus>;
  /** A pass for one remote, or for every one. */
  syncNow(remoteId?: string): Promise<SyncPassReport>;
  listConflicts(gameId?: string): Promise<SyncConflict[]>;
  resolveConflict(conflictId: string, choice: ConflictChoice): Promise<ResolveResult>;
  devices(): Promise<DeviceDto[]>;
  setDeviceName(name: string): Promise<void>;
  forgetDevice(deviceId: string): Promise<void>;
  saveNodes(gameId: string): Promise<SaveNode[]>;
  fetchSave(gameId: string, saveId: string): Promise<void>;
  /** Shows a merged-away record apart again; resolves to that record. */
  splitAlias(aliasId: string): Promise<GameEntity>;
  pendingActions(gameId: string): Promise<PendingAction[]>;
  acceptActions(gameId: string, ids: string[]): Promise<void>;
  rejectActions(gameId: string, ids: string[]): Promise<void>;
  remotes(): Promise<RemoteDto[]>;
  addRemote(extensionId: string, config: Record<string, unknown>, name?: string): Promise<RemoteDto>;
  updateRemote(remoteId: string, config: Record<string, unknown>): Promise<RemoteDto>;
  renameRemote(remoteId: string, name: string): Promise<RemoteDto>;
  setRemoteDatasets(remoteId: string, datasets: Dataset[]): Promise<RemoteDto>;
  removeRemote(remoteId: string): Promise<void>;
  extensionProcesses(): Promise<ExtensionProcess[]>;
  /** Calls `authorize`, `test`, `unlock`, `lock` or `status` of one remote; the answer is the sidecar's. */
  remoteCall(extensionId: string, remoteId: string, method: RemoteMethod, params?: Record<string, unknown>): Promise<unknown>;
  oauthProviders(): Promise<OAuthProviders>;
  /** The instance schema of an installed `Remote` extension, read from its manifest. */
  remoteSchema(extensionId: string): Promise<RemoteSchema>;
  /** Opens an `https://` address in the system browser; anything else is `url.invalid`. */
  openExternalUrl(url: string): Promise<void>;
}
