// The preview's library: the real games in mock_dumps/ when the dev server has
// them, else the invented ones.

import { mapAssets, type GameDetails } from '../media-types';
import type { GameEntity, SaveLineageEntry, TransferJob } from '../types';
import { mockSaves, mockTransfers, transferDestination } from './activity';
import { applyFixtures, mockGames } from './games';
import { sampleDetails } from './media-fixtures';

/** `?mock=empty` and `?mock=sample` force those sets; `auto` prefers the dumps. */
export type MockMode = 'auto' | 'sample' | 'empty';

export interface MockLibrary {
  games: GameEntity[];
  details: Map<string, GameDetails>;
  jobs: TransferJob[];
  saves: SaveLineageEntry[];
}

interface DumpGame {
  appId: number;
  title: string;
  details: GameDetails;
}

/** A dump file as the dev server serves it. Loadable URLs pass through. */
export function dumpUrl(path: string): string {
  if (path.startsWith('/') || path.startsWith('data:')) return path;
  return `/__dumps/files/${path.split('/').map(encodeURIComponent).join('/')}`;
}

async function loadDumps(): Promise<DumpGame[]> {
  // A built bundle has no dump server, and must not ask for one.
  if (!import.meta.env.DEV) return [];
  try {
    const response = await fetch('/__dumps/index.json');
    if (!response.ok) return [];
    const games = (await response.json()) as (DumpGame & { folder: string })[];
    return games.map(({ appId, title, folder, details }) => ({
      appId,
      title,
      details: mapAssets(details, (path) => dumpUrl(`${folder}/${path}`)),
    }));
  } catch {
    return [];
  }
}

/** A stable number from 0 to 99, so sample progress survives a reload. */
function roll(text: string): number {
  let hash = 2166136261;
  for (const char of text) hash = Math.imul(hash ^ char.charCodeAt(0), 16777619);
  return (hash >>> 0) % 100;
}

/** Made-up unlocks: the commoner an achievement, the likelier it is "unlocked". */
function withSampleProgress(details: GameDetails, played: boolean): GameDetails {
  return {
    ...details,
    progress: 'sample',
    achievements: details.achievements.map((item) => ({
      ...item,
      unlocked: played && roll(`${details.canonicalId}/${item.id}`) < (item.percent ?? 25),
    })),
  };
}

function entity(template: GameEntity, { appId, title, details }: DumpGame): GameEntity {
  const images = (['Poster', 'Header'] as const).flatMap((kind) => {
    const url = kind === 'Poster' ? details.art.cover : details.art.header;
    return url ? [{ kind, localPath: null, remoteUrl: url, sortOrder: 0 }] : [];
  });
  return {
    ...template,
    id: `steam-${appId}`,
    canonicalId: details.canonicalId,
    title,
    metadata: {
      description: details.about,
      shortDescription: details.shortDescription,
      developers: details.developers,
      genres: details.genres,
    },
    artwork: { images },
  };
}

export async function loadLibrary(mode: MockMode): Promise<MockLibrary> {
  if (mode === 'empty') return { games: [], details: new Map(), jobs: [], saves: [] };
  const dumps = mode === 'auto' ? await loadDumps() : [];
  const invented = mockGames();
  if (!dumps.length) {
    applyFixtures(invented);
    return { games: invented, details: sampleDetails(invented), jobs: mockTransfers(), saves: mockSaves() };
  }

  // Each dump borrows an invented game's state and playtime. Past the tenth they
  // are installed, so that only one game runs.
  const templates = dumps.map((_, at) => invented[at] ?? invented[at % 2]!);
  const games = dumps.map((dump, at) => entity(templates[at]!, dump));
  applyFixtures(games);
  const details = new Map(
    dumps.map((dump, at) => {
      const played = Object.keys(templates[at]!.playtime.devices).length > 0;
      return [dump.details.canonicalId, withSampleProgress(dump.details, played)];
    }),
  );
  // Mock transfers and saves name invented games: point them at the loaded ones.
  const loaded = new Map(invented.map((game, at) => [game.id, games[at]]));
  const jobs = mockTransfers().flatMap((job) => {
    const game = job.gameId === null ? undefined : loaded.get(job.gameId);
    const old = invented.find((item) => item.id === job.gameId);
    if (!game || !old) return [];
    return [{
      ...job,
      gameId: game.id,
      title: job.title.replace(old.title, game.title),
      destination: transferDestination(game.title),
    }];
  });
  const saves = mockSaves().flatMap((save) => {
    const game = loaded.get(save.gameId);
    return game ? [{ ...save, gameId: game.id }] : [];
  });
  return { games, details, jobs, saves };
}
