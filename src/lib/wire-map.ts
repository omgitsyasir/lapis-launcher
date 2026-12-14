// Pure mappers between the engine's wire shapes and what the window uses. No Svelte or
// Tauri imports, so node --test can load it.

import type { ArtworkImage } from './artwork-types';
import type { CompatProbe, ProcessorStatus } from './compat-types';
import type { GameEntity } from './types';
import type {
  MediaOverride, MediaOverrideInput, ScreenshotInput, TrailerInput, UserDetails,
} from './user-types';

const WEB = /^https?:\/\//i;

/** An http(s) URL as it is; anything else (a file path) goes through `toUrl`. */
export function mediaUrl(path: string, toUrl: (path: string) => string): string {
  return WEB.test(path) ? path : toUrl(path);
}

type ToUrl = (path: string) => string;

/** A cached file gets a loadable URL; a remote-only image keeps its address. */
function image(item: ArtworkImage, toUrl: ToUrl): ArtworkImage {
  return item.localPath ? { ...item, remoteUrl: mediaUrl(item.localPath, toUrl) } : item;
}

const optional = (item: ArtworkImage | null | undefined, toUrl: ToUrl): ArtworkImage | null =>
  item ? image(item, toUrl) : null;

type Posters = { poster: ArtworkImage | null }[];
type Shots = { full: ArtworkImage; thumb: ArtworkImage | null }[];

const shots = (list: Shots, toUrl: ToUrl) =>
  list.map((shot) => ({ ...shot, full: image(shot.full, toUrl), thumb: optional(shot.thumb, toUrl) }));
const posters = <T extends Posters[number]>(list: T[], toUrl: ToUrl) =>
  list.map((trailer) => ({ ...trailer, poster: optional(trailer.poster, toUrl) }));

/** The engine hands over absolute files (Rust resolves them); the window needs URLs. */
export function gameWithUrls(game: GameEntity, toUrl: ToUrl): GameEntity {
  const { artwork, effective } = game;
  const withMedia = {
    ...game,
    artwork: {
      ...artwork,
      images: artwork.images.map((item) => image(item, toUrl)),
      ...(artwork.logo !== undefined && { logo: optional(artwork.logo, toUrl) }),
      ...(artwork.screenshots && { screenshots: shots(artwork.screenshots, toUrl) }),
      ...(artwork.trailers && { trailers: posters(artwork.trailers, toUrl) }),
    },
  };
  if (!effective) return withMedia;
  return {
    ...withMedia,
    effective: {
      ...effective,
      icon: optional(effective.icon, toUrl),
      cover: optional(effective.cover, toUrl),
      background: optional(effective.background, toUrl),
      logo: optional(effective.logo, toUrl),
      screenshots: shots(effective.screenshots ?? [], toUrl),
      trailers: posters(effective.trailers ?? [], toUrl),
    },
  };
}

/** The stored probe, or `null` when none ran (or the game predates probes). */
export const probeOf = (game: GameEntity): CompatProbe | null => game.probe ?? null;

export const processorStatusOf = (game: GameEntity): ProcessorStatus | null =>
  game.processor?.status ?? null;

function overrideInput(over: MediaOverride): MediaOverrideInput {
  return over.kind === 'local' ? { kind: 'stored', path: over.path } : { kind: 'url', url: over.url };
}

/**
 * The player's screenshot and trailer lists as inputs, so saving them back changes nothing:
 * local copies by their stored path, remote ones by address; an unset list stays `null`.
 */
export function userMediaInputs(
  user: Pick<UserDetails, 'screenshots' | 'trailers'>,
): { screenshots: ScreenshotInput[] | null; trailers: TrailerInput[] | null } {
  return {
    screenshots:
      user.screenshots?.map((shot) => ({
        full: overrideInput(shot.full),
        thumb: shot.thumb ? overrideInput(shot.thumb) : null,
      })) ?? null,
    trailers:
      user.trailers?.map((trailer) => ({
        name: trailer.name,
        poster: trailer.poster ? overrideInput(trailer.poster) : null,
        webm: trailer.webm,
        mp4: trailer.mp4,
        hls: trailer.hls,
      })) ?? null,
  };
}
