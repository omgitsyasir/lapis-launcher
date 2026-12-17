// What the engine pushes to the window: the event union and the records it carries.

import type { MigrationStep } from './store-id-migration-types';
import type { ProcessorRecord, ProcessorTrigger } from './processor-types';
import type { StorageUsage } from './storage-types';
import type { Dataset, ExtensionProcessState, SyncEventError, SyncEventState } from './sync-types';
import type { FriendState } from './friends-types';
import type { GameRef } from './profile-types';
import type { InitialDataset } from './user-identity-types';
import type { GameState, LaunchNotice, TransferJob } from './types';

export interface ExitSummary {
  exitCode: number | null;
  playedSeconds: number;
  saveId: string | null;
  notices: LaunchNotice[];
  errors: string[];
  detached: boolean;
}

export interface Diagnostic {
  id: number;
  runId: string;
  time: string;
  level: 'info' | 'warning' | 'error';
  source: 'engine' | 'recovery' | 'extension' | 'launch' | 'transfer';
  code: string;
  message: string;
  game: string | null;
}

export type ConflictReason = 'conflictCopy' | 'changedOutside' | 'diverged';

export type EngineEvent =
  | { type: 'extensionConfigChanged'; id: string }
  | { type: 'transferChanged'; job: TransferJob }
  | { type: 'transferRemoved'; id: string }
  | { type: 'gameStarted'; gameId: string; sessionId: string | null; pid: number | null }
  | { type: 'gameExited'; gameId: string; summary: ExitSummary }
  | { type: 'gameStateChanged'; gameId: string; state: GameState | null }
  | { type: 'gameChanged'; gameId: string }
  | { type: 'gameSuspended'; gameId: string }
  | { type: 'gameResumed'; gameId: string }
  | { type: 'achievementUnlocked'; gameId: string; apiName: string; unlockedAt: string; source?: string }
  | {
      type: 'richPresence';
      gameId: string;
      platform: string;
      status: string | null;
      fields: Record<string, string>;
    }
  | { type: 'processorStarted'; gameId: string; toolId: string; trigger: ProcessorTrigger }
  | { type: 'processorFinished'; gameId: string; record: ProcessorRecord }
  | { type: 'diagnostic'; diagnostic: Diagnostic }
  | { type: 'saveConflict'; gameId: string; reason: ConflictReason; saveId: string | null }
  | {
      type: 'syncStateChanged';
      state: SyncEventState;
      remoteId?: string;
      gameIds?: string[];
      datasets?: Dataset[];
      error?: SyncEventError;
    }
  // Core sends the kind only: the identity itself is read again.
  | { type: 'identityChanged'; state: 'none' | 'ready' }
  // Core sends it for every dataset; the window waits on the `InitialDataset` ones.
  | { type: 'initialSyncComplete'; dataset: InitialDataset | Dataset | 'joinMailbox' }
  | { type: 'deviceRevoked'; deviceId: string }
  | { type: 'joinRequested'; requestId: string; deviceId: string; name: string; os: string }
  | {
      type: 'storeIdMigrationProgress';
      namespace: string;
      gameId: string;
      step: MigrationStep;
      done: number;
      total: number;
    }
  | { type: 'friendChanged'; userId: string; state: FriendState | 'none' }
  | { type: 'friendRequestReceived'; userId: string; displayName?: string }
  | { type: 'friendDocumentsChanged'; userId: string; kinds: string[] }
  | { type: 'friendPresenceChanged'; userId: string; online: boolean; inGame?: GameRef }
  | { type: 'storeIdCollision'; namespace: string; friendUserId: string; shouldChange: boolean }
  | { type: 'identityRotationSeen'; oldUserId: string; newUserId: string }
  | { type: 'friendRotated'; oldUserId: string; newUserId: string }
  | { type: 'conflictDetected'; conflictId: string; dataset: Dataset; gameId: string }
  | { type: 'conflictResolved'; conflictId: string; gameId: string; saveId: string; byDeviceId: string }
  | { type: 'saveFetchProgress'; gameId: string; saveId: string; bytesDone: number; bytesTotal: number }
  | { type: 'storageUsageChanged'; usage: StorageUsage }
  | { type: 'hostSettingsChanged'; host: string }
  | { type: 'gameExtensionSettingsChanged'; gameId: string; extensionId: string }
  | { type: 'runAttributesChanged'; gameId: string; runId: string; attributes: Record<string, string> }
  | { type: 'extensionNotification'; id: string; method: string; params: unknown }
  | {
      type: 'extensionProcessChanged';
      id: string;
      state: ExtensionProcessState;
      restarts: number;
      message?: string;
    }
  | {
      type: 'extensionsChanged' | 'connectivityChanged' | 'resync' | 'shutDown'
        | 'remotesChanged' | 'devicesChanged';
    };
