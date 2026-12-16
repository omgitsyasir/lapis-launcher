// Config path rules and their dry run (lapis-engine, see docs/reference/commands/config_paths.md).

import type { GameEntity } from './types';

/** Where one of a game's config files is, as a source pattern. */
export interface ConfigPathRule {
  path: string;
  /** Whether snapshots capture the matched files and restore them with the saves. */
  snapshot: boolean;
}

/** What one rule names now. */
export interface ConfigPathTest {
  /** Sorted. */
  matchedFiles: string[];
  totalBytes: number;
}

export interface ConfigPathsApi {
  /** Replaces the game's rules. Refused while it runs (`game.running`) or while a restore is
   *  unfinished (`saves.restorePending`). Emits `gameChanged`. */
  setConfigPaths(gameId: string, rules: ConfigPathRule[]): Promise<GameEntity>;
  /** What one rule would match now; allowed while the game runs. Records nothing. */
  testConfigPath(gameId: string, rule: ConfigPathRule): Promise<ConfigPathTest>;
}
