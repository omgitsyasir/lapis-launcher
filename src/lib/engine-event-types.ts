// What the engine pushes to the window: the event union and the records it carries.

import type { ProcessorRecord, ProcessorTrigger } from './processor-types';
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
  | { type: 'extensionsChanged' | 'connectivityChanged' | 'resync' | 'shutDown' };
