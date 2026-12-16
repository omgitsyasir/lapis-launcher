// Achievement source rules, formats and the dry run (lapis-engine, see docs/reference/commands/achievement_sources.md).

import type { GameEntity } from './types';

/** Where a game's achievement file is, as a source pattern, and how to read it. */
export interface AchievementSource {
  path: string;
  /** A format id from `achievementFormats()`. */
  format: string;
}

/** One built-in achievement file format. */
export interface AchievementFormat {
  id: string;
  displayName: string;
  /** Where the layout usually lives, as source patterns. */
  defaultPaths: string[];
}

export interface AchievementSourceTest {
  matchedFiles: string[];
  /** Achievements named in the readable files, locked ones included. */
  parsed: number;
  unlocked: number;
  /** The first file that could not be read. */
  error?: { code: string; message: string };
}

export interface AchievementSourcesApi {
  /** Replaces the game's rules; allowed while it runs. Emits `gameChanged`. */
  setAchievementSources(gameId: string, rules: AchievementSource[]): Promise<GameEntity>;
  achievementFormats(): Promise<AchievementFormat[]>;
  /** What one rule would read now. Records nothing. */
  testAchievementSource(gameId: string, rule: AchievementSource): Promise<AchievementSourceTest>;
}
