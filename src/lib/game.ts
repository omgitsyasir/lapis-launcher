import type { SetupStatus } from './install-types';
import type { InstallOrigin } from './play-types';
import { effectiveOf } from './effective';
import type { GameEntity, GameState } from './types';

/** What the screens show of a game. */
export interface GameView {
  id: string;
  canonicalId: string;
  title: string;
  /** What the library sorts by. */
  sortTitle: string;
  favorite: boolean;
  hidden: boolean;
  developer: string;
  genre: string;
  /** The long text and the short one; either can be empty. */
  description: string;
  summary: string;
  cover: string | null;
  header: string | null;
  /** A background the player chose, if one the window can load. */
  background: string | null;
  state: GameState;
  stateDetail: string | null;
  playtimeMinutes: number;
  lastPlayed: string | null;
  sizeBytes: number | null;
  canPlay: boolean;
  /** Whether it can be launched here; `needsSetup` has nothing to run yet. */
  setup: SetupStatus;
  /** Launch action names, the one the engine runs when none is named first. */
  actions: string[];
  /** Provider keys of the overlay layers on the game now. */
  overlays: string[];
  /** Where the game's files are, if anywhere. */
  installDir: string | null;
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
  const eff = game.effective ?? effectiveOf(game);
  const chosen = game.user?.background ?? null;
  const background = chosen ? (eff.background?.remoteUrl ?? null) : null;
  return {
    id: game.id,
    canonicalId: game.canonicalId,
    title: eff.title,
    sortTitle: eff.sortTitle,
    favorite: eff.favorite,
    hidden: eff.hidden,
    developer: eff.developers.join(', '),
    genre: eff.genres.join(', '),
    description: eff.description ?? '',
    summary: game.metadata.shortDescription ?? '',
    cover: loadable(eff.cover?.remoteUrl ?? null) ? eff.cover!.remoteUrl : imageOf(game, 'Poster'),
    header: imageOf(game, 'Header'),
    background: loadable(background) ? background : null,
    state: game.state,
    stateDetail: game.stateDetail,
    playtimeMinutes: Math.floor(eff.playtimeSeconds / 60),
    lastPlayed: eff.lastPlayed,
    sizeBytes: game.installSizeBytes,
    canPlay: game.capabilities.canPlay,
    setup: game.capabilities.setup,
    actions: actionNames(game.actions ?? []),
    overlays: game.overlay.layers.map((layer) => layer.providerKey),
    installDir: game.installDir,
    installOrigin: game.installOrigin,
    canUninstall: game.capabilities.canUninstall,
    canShareP2P: game.capabilities.canShareP2P === true,
  };
}
