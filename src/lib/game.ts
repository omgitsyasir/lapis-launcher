import type { ConfigPathRule } from './config-path-types';
import type { SetupStatus } from './install-types';
import type { InstallOrigin } from './play-types';
import { effectiveOf } from './effective';
import { loadable, userLoadable } from './image-url';
import type { GameProcessor } from './processor-types';
import type { GameSync } from './sync-types';
import type { GameEntity, GameState } from './types';
import type { DlcEntry, GameVersion, VersionCheck } from './version-types';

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
  logo: string | null;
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
  canRescan: boolean;
  canVerify: boolean;
  canShareP2P: boolean;
  processor: GameProcessor | null;
  dlc: DlcEntry[];
  version: GameVersion | null;
  availableVersion: GameVersion | null;
  versionCheck: VersionCheck | null;
  /** The executable of the primary action, else of the first action that has one. */
  primaryExe: string | null;
  /** Config files the engine tracks; the Saves panel shows what snapshots cover. */
  configPaths: ConfigPathRule[];
  /** The engine's cloud-sync state for this game; null until sync reports one. */
  sync: GameSync | null;
  /** Other records of this game that sync merged into this one; each can be split apart. */
  aliases: string[];
}

export { loadable, userLoadable };

function imageOf(game: GameEntity, kind: 'Poster' | 'Header' | 'Logo'): string | null {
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

function primaryExeOf(actions: NonNullable<GameEntity['actions']>): string | null {
  const primary = actions.find((action) => action.isPrimary && action.executable);
  return (primary ?? actions.find((action) => action.executable))?.executable ?? null;
}

export function toGameView(game: GameEntity): GameView {
  const eff = game.effective ?? effectiveOf(game);
  const chosen = game.user?.background ?? null;
  const background = chosen ? (eff.background?.remoteUrl ?? null) : null;
  const coverUrl = eff.cover?.remoteUrl ?? null;
  const coverOk = game.user?.cover?.kind === 'remote' ? userLoadable(coverUrl) : loadable(coverUrl);
  const backgroundOk = chosen?.kind === 'remote' ? userLoadable(background) : loadable(background);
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
    cover: coverOk ? coverUrl : imageOf(game, 'Poster'),
    header: imageOf(game, 'Header'),
    logo: imageOf(game, 'Logo'),
    background: backgroundOk ? background : null,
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
    canRescan: typeof game.installDir === 'string' && game.installDir !== '',
    canVerify: game.capabilities.canVerify === true,
    canShareP2P: game.capabilities.canShareP2P === true,
    processor: game.processor ?? null,
    dlc: game.dlc ?? [],
    version: game.version ?? null,
    availableVersion: game.availableVersion ?? null,
    versionCheck: game.versionCheck ?? null,
    primaryExe: primaryExeOf(game.actions ?? []),
    configPaths: game.configPaths ?? [],
    sync: game.sync ?? null,
    aliases: game.aliases ?? [],
  };
}
