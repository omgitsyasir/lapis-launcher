// The mock's per-game extension settings: an in-memory map, the keys a game sets itself.

import type { GameExtensionSettingsApi } from '../extension-types';
import type { EngineError } from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

export function createMockGameSettings(host: { game: (id: string) => unknown }): GameExtensionSettingsApi {
  const stored = new Map<string, Record<string, unknown>>();
  const keyOf = (gameId: string, extensionId: string) => `${gameId}\u0000${extensionId.toLowerCase()}`;

  return {
    gameExtensionSettings: async (gameId, extensionId) => {
      host.game(gameId);
      return structuredClone(stored.get(keyOf(gameId, extensionId)) ?? {});
    },
    setGameExtensionSettings: async (gameId, extensionId, values) => {
      host.game(gameId);
      if (typeof values !== 'object' || values === null || Array.isArray(values)) {
        fail('extension.invalidConfig', 'game settings must be an object');
      }
      const kept = structuredClone(values);
      if (Object.keys(kept).length === 0) stored.delete(keyOf(gameId, extensionId));
      else stored.set(keyOf(gameId, extensionId), kept);
      return structuredClone(kept);
    },
    effectiveGameExtensionSettings: async (gameId, extensionId) => {
      host.game(gameId);
      return structuredClone(stored.get(keyOf(gameId, extensionId)) ?? {});
    },
  };
}
