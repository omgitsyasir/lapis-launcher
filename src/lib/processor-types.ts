// The executable processor (lapis-core beta.5: lapis-processor schema).

import type { GameEntity } from './types';

export type ProcessorStatus = 'applied' | 'notNeeded' | 'failed' | 'off' | 'pending';
export type ProcessorTrigger = 'auto' | 'launch' | 'rerun';

export interface ProcessorTool {
  /** `^[a-z0-9]([a-z0-9._-]{0,62}[a-z0-9])?$`; names the cache folder. */
  id: string;
  name: string;
  /** Absolute path of the program or script. */
  path: string;
  args: string;
  outputPattern: string;
  timeoutSec: number;
}

export interface ProcessorSettings {
  tools: ProcessorTool[];
}

/** What a client sends to choose a game's tool. */
export interface GameProcessorConfig {
  enabled: boolean;
  toolId: string | null;
  /** Relative to the install folder; `null` is the game's primary executable. */
  exe: string | null;
}

/** Only applied, notNeeded and failed are stored in a record. */
export interface ProcessorRecord {
  status: 'applied' | 'notNeeded' | 'failed';
  sourceSha256: string;
  toolId: string;
  outputPath?: string | null;
  ranAt: string;
  message?: string | null;
}

export interface GameProcessor {
  enabled: boolean;
  toolId: string | null;
  exe: string | null;
  status: ProcessorStatus;
  record: ProcessorRecord | null;
}

export interface ProcessorApi {
  processorSettings(): Promise<ProcessorSettings>;
  setProcessorSettings(settings: ProcessorSettings): Promise<void>;
  setGameProcessor(gameId: string, config: GameProcessorConfig): Promise<GameEntity>;
  rerunProcessor(gameId: string): Promise<ProcessorRecord>;
  clearProcessorCache(gameId: string): Promise<GameEntity>;
}
