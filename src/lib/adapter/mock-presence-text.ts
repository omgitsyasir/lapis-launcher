// The mock `presence_text`: one real (Steam) game of the preview's library has a table of
// `steam-rich-presence` texts; every other game has none, like a game no provider knows.

import type { DiscordPresenceApi, PresenceTextDto } from '../discord-types';

import { STEAM_STATUS_TOKEN as STATUS_TOKEN } from '../discord-sample.ts';

interface Host {
  games: () => { id: string; canonicalId: string }[];
  game: (id: string) => unknown;
}

export function createMockPresenceText(host: Host): DiscordPresenceApi {
  return {
    presenceText: async (gameId, language) => {
      host.game(gameId);
      const first = host.games().find((game) => /^steam:\d+$/.test(game.canonicalId));
      if (!first || first.id !== gameId) return null;
      const table: PresenceTextDto = {
        provider: 'steam',
        format: 'steam-rich-presence',
        language,
        tokens: { [STATUS_TOKEN]: 'Browsing the main menu, level %level%', '#Status_Lobby': 'In the lobby' },
        fallback: { language: 'english', tokens: { '#Status_Lobby': 'In the lobby' } },
        fetchedAtMs: 0,
        maxAgeSeconds: 3600,
      };
      return structuredClone(table);
    },
  };
}
