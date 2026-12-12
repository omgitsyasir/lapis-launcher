import type { GameEntity, GameState } from './types';

/** What the screens show of a game. */
export interface GameView {
  id: string;
  title: string;
  developer: string;
  genre: string;
  description: string;
  cover: string | null;
  state: GameState;
  stateDetail: string | null;
  playtimeMinutes: number;
  lastPlayed: string | null;
  sizeBytes: number | null;
  canPlay: boolean;
}

// Only images the window can load as they are; local files and http are not handled yet.
const loadable = (url: string | null): url is string =>
  url !== null && (url.startsWith('data:') || (url.startsWith('/') && !url.startsWith('//')));

function coverOf(game: GameEntity): string | null {
  const posters = game.artwork.images
    .filter((image) => image.kind === 'Poster')
    .sort((a, b) => a.sortOrder - b.sortOrder);
  return posters.map((image) => image.remoteUrl).find(loadable) ?? null;
}

export function toGameView(game: GameEntity): GameView {
  const devices = Object.values(game.playtime.devices);
  const seconds = devices.reduce((sum, device) => sum + device.seconds, 0);
  const lastPlayed = devices
    .map((device) => device.lastPlayed)
    .filter((at): at is string => at !== null)
    .sort((a, b) => Date.parse(b) - Date.parse(a))[0];
  return {
    id: game.id,
    title: game.title,
    developer: game.metadata.developers.join(', '),
    genre: game.metadata.genres.join(', '),
    description: game.metadata.description ?? game.metadata.shortDescription ?? '',
    cover: coverOf(game),
    state: game.state,
    stateDetail: game.stateDetail,
    playtimeMinutes: Math.floor(seconds / 60),
    lastPlayed: lastPlayed ?? null,
    sizeBytes: game.installSizeBytes,
    canPlay: game.capabilities.canPlay,
  };
}
