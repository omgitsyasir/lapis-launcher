import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { mapAssets, type GameDetails } from '../media-types';
import type { ArtworkImage, EngineEvent, GameEntity, LapisApi } from '../types';

const assetUrl = (path: string): string => convertFileSrc(path);

/** Sidecar data by canonical id. Extras only: a failed read leaves the games as they are. */
async function media(canonicalIds: string[]): Promise<Map<string, GameDetails>> {
  try {
    const found = await invoke<Record<string, GameDetails>>('game_media', { canonicalIds });
    return new Map(
      Object.entries(found).map(([id, details]) => [id, mapAssets(details, assetUrl)]),
    );
  } catch {
    return new Map();
  }
}

/** Sidecar artwork sorts after the engine's own, and only gaps in metadata are filled. */
function merge(game: GameEntity, details: GameDetails | undefined): GameEntity {
  if (!details) return game;
  const images: ArtworkImage[] = (
    [['Poster', details.art.cover], ['Header', details.art.header]] as const
  ).flatMap(([kind, url]) =>
    url ? [{ kind, localPath: null, remoteUrl: url, sortOrder: Number.MAX_SAFE_INTEGER }] : [],
  );
  const { metadata } = game;
  return {
    ...game,
    artwork: { images: [...game.artwork.images, ...images] },
    metadata: {
      description: metadata.description ?? details.about,
      shortDescription: metadata.shortDescription ?? details.shortDescription,
      developers: metadata.developers.length ? metadata.developers : details.developers,
      genres: metadata.genres.length ? metadata.genres : details.genres,
    },
  };
}

export const tauriApi: LapisApi = {
  status: () => invoke('get_engine_status'),
  listGames: async () => {
    const games = await invoke<GameEntity[]>('list_games');
    const found = await media(games.map((game) => game.canonicalId));
    return games.map((game) => merge(game, found.get(game.canonicalId)));
  },
  getGame: async (id) => {
    const game = await invoke<GameEntity | null>('get_game', { id });
    if (!game) return null;
    return merge(game, (await media([game.canonicalId])).get(game.canonicalId));
  },
  gameDetails: async (canonicalId) => (await media([canonicalId])).get(canonicalId) ?? null,
  assetUrl,
  launchGame: (request) => invoke('launch_game', { request }),
  stopGame: (gameId) => invoke('stop_game', { gameId }),
  listTransfers: (limit) => invoke('list_transfers', { limit }),
  pauseTransfer: (id) => invoke('pause_transfer', { id }),
  resumeTransfer: (id) => invoke('resume_transfer', { id }),
  cancelTransfer: (id) => invoke('cancel_transfer', { id }),
  discardTransfer: (id) => invoke('discard_transfer', { id }),
  snapshotSaves: (request) => invoke('snapshot_saves', { request }),
  restoreSaves: (request, saveId) => invoke('restore_saves', { request, saveId }),
  saveHistory: (gameId, limit) => invoke('save_history', { gameId, limit }),
  listSaves: (limitPerGame) => invoke('list_saves', { limitPerGame }),
  listExtensions: () => invoke('list_extensions'),
  reloadExtensions: () => invoke('reload_extensions'),
  setExtensionEnabled: (id, enabled) => invoke('set_extension_enabled', { id, enabled }),
  approveExtension: (id, version) => invoke('approve_extension', { id, version }),
  revokeExtensionApproval: (id, version) => invoke('revoke_extension_approval', { id, version }),
  trustPublisher: (key, name) => invoke('trust_publisher', { key, name }),
  untrustPublisher: (key) => invoke('untrust_publisher', { key }),
  playtimeDays: async () => null,
  subscribe: (handler) => listen<EngineEvent>('engine-event', (event) => handler(event.payload)),
};
