// The config path half of the mock engine. It makes the engine's checks (see config-path-logic.ts)
// and refuses a running game like the engine; there is no restore-pending state here. The dry run
// is deterministic: a path under {InstallDir} (with {InstallDir} read as C:/Games/Preview) matches
// one file of 2048 bytes, or two files of 3072 bytes when the file name has a wildcard (each * or ?
// read as `a`, then `b`); a path containing `missing`, or not under {InstallDir}, matches nothing.

import { configPathProblem } from '../config-path-logic.ts';
import type { ConfigPathsApi, ConfigPathTest } from '../config-path-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

const ROOT = 'C:/Games/Preview';

function dryRun(path: string): ConfigPathTest {
  if (!path.startsWith('{InstallDir}') || path.includes('missing')) {
    return { matchedFiles: [], totalBytes: 0 };
  }
  const file = path.replace('{InstallDir}', ROOT);
  if (!/[*?]/.test(file)) return { matchedFiles: [file], totalBytes: 2048 };
  return {
    matchedFiles: ['a', 'b'].map((letter) => file.replace(/[*?]/g, letter)).sort(),
    totalBytes: 3072,
  };
}

export function createMockConfigPaths({ game, emit }: Host): ConfigPathsApi {
  const check = (rules: Parameters<typeof configPathProblem>[0]) => {
    const problem = configPathProblem(rules);
    if (problem) fail(problem.code, problem.message);
  };

  return {
    setConfigPaths: async (gameId, rules) => {
      check(rules);
      const target = game(gameId);
      if (target.state === 'Running' || target.state === 'Suspended') {
        fail('game.running', 'Close the game first.');
      }
      target.configPaths = structuredClone(rules);
      emit({ type: 'gameChanged', gameId });
      return structuredClone(target);
    },
    testConfigPath: async (gameId, rule) => {
      check([rule]);
      game(gameId);
      return dryRun(rule.path);
    },
  };
}
