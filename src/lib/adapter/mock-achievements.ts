// The achievement source half of the mock engine. It makes the engine's checks (see
// achievement-source-logic.ts); the dry run is deterministic: a pattern under {InstallDir}
// in a gse or codex format finds one file (12 achievements, 3 unlocked), a path containing
// `broken` finds one unreadable file, anything else matches nothing.

import { sourceProblem } from '../achievement-source-logic.ts';
import type {
  AchievementFormat, AchievementSource, AchievementSourcesApi, AchievementSourceTest,
} from '../achievement-types';
import { ACHIEVEMENT_FORMATS } from '../mock/achievement-formats.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

export function createMockAchievements({ game, emit }: Host): AchievementSourcesApi {
  const ids = ACHIEVEMENT_FORMATS.map((format) => format.id);

  const check = (rules: AchievementSource[]) => {
    const problem = sourceProblem(rules, ids);
    if (problem) fail(problem.code, problem.message);
  };

  return {
    // Core allows this while the game runs (the watcher rereads the rules on every poll), unlike
    // set_config_paths: no running check here.
    setAchievementSources: async (gameId, rules) => {
      check(rules);
      const target = game(gameId);
      target.achievementSources = structuredClone(rules);
      emit({ type: 'gameChanged', gameId });
      return structuredClone(target);
    },
    achievementFormats: async (): Promise<AchievementFormat[]> => structuredClone(ACHIEVEMENT_FORMATS),
    testAchievementSource: async (gameId, rule): Promise<AchievementSourceTest> => {
      check([rule]);
      game(gameId);
      if (rule.path.includes('broken')) {
        const file = rule.path.replace('{InstallDir}', 'C:/Games/Preview');
        return {
          matchedFiles: [file], parsed: 0, unlocked: 0,
          error: { code: 'achievements.sourceUnreadable', message: `${file}: the file is not valid` },
        };
      }
      const readable = rule.path.startsWith('{InstallDir}') && ['gse', 'codex'].includes(rule.format);
      if (!readable) return { matchedFiles: [], parsed: 0, unlocked: 0 };
      return {
        matchedFiles: [rule.path.replace('{InstallDir}', 'C:/Games/Preview').replace('*', 'steam')],
        parsed: 12, unlocked: 3,
      };
    },
  };
}
