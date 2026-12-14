import type { CompatApi } from '../compat-types';
import { PROBES, PROCESSOR } from '../mock/compat-fixtures';
import type { GameEntity } from '../types';

/** The preview's compatibility probe: fixtures for the sample games, nothing for the rest. */
export function createMockCompat({ game }: { game: (id: string) => GameEntity }): CompatApi {
  const known = (id: string): string | null => {
    try {
      return game(id).id;
    } catch {
      return null;
    }
  };
  return {
    probeGame: async (gameId) => {
      const id = known(gameId);
      return id ? structuredClone(PROBES[id] ?? null) : null;
    },
    processorStatus: async (gameId) => {
      const id = known(gameId);
      return id ? (PROCESSOR[id] ?? null) : null;
    },
  };
}
