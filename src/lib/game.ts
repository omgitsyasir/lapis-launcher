import type { InstallOrigin } from './play-types';
import type { GameEntity, GameState } from './types';

/** What the screens show of a game. */
export interface GameView {
  id: string;
  canonicalId: string;
  title: string;
  developer: string;
  genre: string;
  /** The long text and the short one; either can be empty. */
  description: string;
  summary: string;
  cover: string | null;
  header: string | null;
  state: GameState;
  stateDetail: string | null;
  playtimeMinutes: number;
  lastPlayed: string | null;
  sizeBytes: number | null;
  canPlay: boolean;
  /** Launch action names, the one the engine runs when none is named first. */
  actions: string[];
  /** Provider keys of the overlay layers on the game now. */
  overlays: string[];
  installOrigin: InstallOrigin;
  canUninstall: boolean;
  canShareP2P: boolean;
}

// Only images the window can load as they are: inline, same origin, or the asset protocol.
const ASSET = /^(asset:\/\/|https?:\/\/asset\.localhost\/)/;
export const loadable = (url: string | null): url is string =>
  url !== null &&
  (url.startsWith('data:') || (url.startsWith('/') && !url.startsWith('//')) || ASSET.test(url));

function imageOf(game: GameEntity, kind: 'Poster' | 'Header'): string | null {
  const images = game.artwork.images
    .filter((image) => image.kind === kind)
    .sort((a, b) => a.sortOrder - b.sortOrder);
  return images.map((image) => image.remoteUrl).find(loadable) ?? null;
}

// A name can repeat, once per operating system.
function actionNames(actions: NonNullable<GameEntity['actions']>): string[] {
  const ordered = [...actions].sort((a, b) => Number(b.isPrimary) - Number(a.isPrimary));
  return [...new Set(ordered.map((action) => action.name))];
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
    canonicalId: game.canonicalId,
    title: game.title,
    developer: game.metadata.developers.join(', '),
    genre: game.metadata.genres.join(', '),
    description: game.metadata.description ?? '',
    summary: game.metadata.shortDescription ?? '',
    cover: imageOf(game, 'Poster'),
    header: imageOf(game, 'Header'),
    state: game.state,
    stateDetail: game.stateDetail,
    playtimeMinutes: Math.floor(seconds / 60),
    lastPlayed: lastPlayed ?? null,
    sizeBytes: game.installSizeBytes,
    canPlay: game.capabilities.canPlay,
    actions: actionNames(game.actions ?? []),
    overlays: game.overlay.layers.map((layer) => layer.providerKey),
    installOrigin: game.installOrigin,
    canUninstall: game.capabilities.canUninstall,
    canShareP2P: game.capabilities.canShareP2P === true,
  };
}
