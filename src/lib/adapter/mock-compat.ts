// The probe half of the mock engine. A probe lives on the mock game (`probe`), so what
// `getGame` returns and what `probeGame` answers are the same. Fixed data, no clock.

import type { CompatApi } from '../compat-types';
import {
  FOLDER_PROBE, GENERIC_PROBE, mockFeatures, PROBES, processorFixture, suggestionsFor,
} from '../mock/compat-fixtures.ts';
import { ruleSuggestionsFor } from '../mock/rule-suggestions.ts';
import { SETUP_PROBES } from '../mock/setup-fixtures.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';

function fail(code: string, message: string): never {
  throw { code, message } satisfies EngineError;
}

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
}

/** Gives the sample games their probe and processor, once, when the library has loaded. */
export function seedCompat(games: GameEntity[]): void {
  for (const game of games) {
    const probe = PROBES[game.id];
    if (probe && game.probe === undefined) game.probe = structuredClone(probe);
    const processor = processorFixture(game.id);
    if (processor && game.processor === undefined) game.processor = processor;
  }
}

/** The preview's compatibility probe: fixtures for the sample games, nothing for the rest. */
export function createMockCompat({ game, emit }: Host): CompatApi {
  const known = (id: string): GameEntity | null => {
    try {
      return game(id);
    } catch {
      return null;
    }
  };
  return {
    engineFeatures: async () => mockFeatures(),
    probeGame: async (gameId) => structuredClone(known(gameId)?.probe ?? null),
    processorStatus: async (gameId) => known(gameId)?.processor?.status ?? null,
    rescanGame: async (gameId) => {
      const target = game(gameId);
      if (!target.installDir) fail('game.notInstalled', 'The game is not installed here.');
      target.probe = structuredClone(PROBES[target.id] ?? SETUP_PROBES[target.id] ?? GENERIC_PROBE);
      emit({ type: 'gameChanged', gameId: target.id });
      return structuredClone(target.probe);
    },
    probeFolder: async (path) => {
      if (!path.trim()) fail('game.notInstalled', 'The folder is not there.');
      return structuredClone(FOLDER_PROBE);
    },
    suggestSavePaths: async (gameId) => suggestionsFor(game(gameId).id),
    suggestRules: async (gameId) => ruleSuggestionsFor(game(gameId)),
  };
}
