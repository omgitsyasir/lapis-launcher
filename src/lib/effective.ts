// What a game shows: the player's override, else the provider's or ledger's value.
// Mirrors lapis-domain `EffectiveDetails::of`. Pure, so node --test can load it.

import type { ArtworkImage, ArtworkScreenshot, ArtworkTrailer } from './artwork-types';
import type { GameEntity } from './types';
import { defaultUserDetails } from './user-types.ts';
import type { EffectiveDetails, MediaOverride, UserDetails } from './user-types';

type Kind = 'Icon' | 'Poster' | 'Hero' | 'Logo' | 'Screenshot' | 'Video';

function fromOverride(over: MediaOverride, kind: Kind): ArtworkImage {
  const base = { kind, localPath: null, remoteUrl: null, sortOrder: 0 };
  return over.kind === 'local' ? { ...base, localPath: over.path } : { ...base, remoteUrl: over.url };
}

function image(over: MediaOverride | null, game: GameEntity, kind: Kind): ArtworkImage | null {
  if (over) return fromOverride(over, kind);
  const found = game.artwork.images
    .filter((item) => item.kind === kind)
    .sort((a, b) => a.sortOrder - b.sortOrder)[0];
  return found ?? null;
}

function logo(over: MediaOverride | null, game: GameEntity): ArtworkImage | null {
  return over ? fromOverride(over, 'Logo') : (game.artwork.logo ?? image(null, game, 'Logo'));
}

function screenshots(user: UserDetails, game: GameEntity): ArtworkScreenshot[] {
  if (user.screenshots) {
    return user.screenshots.map((shot) => ({
      full: fromOverride(shot.full, 'Screenshot'),
      thumb: shot.thumb && fromOverride(shot.thumb, 'Screenshot'),
    }));
  }
  if (game.artwork.screenshots?.length) return game.artwork.screenshots;
  return game.artwork.images
    .filter((item) => item.kind === 'Screenshot')
    .sort((a, b) => a.sortOrder - b.sortOrder)
    .map((full) => ({ full, thumb: null }));
}

function trailers(user: UserDetails, game: GameEntity): ArtworkTrailer[] {
  if (!user.trailers) return game.artwork.trailers ?? [];
  return user.trailers.map((item) => ({
    ...item,
    poster: item.poster && fromOverride(item.poster, 'Video'),
  }));
}

export function effectiveOf(game: GameEntity): EffectiveDetails {
  const user = game.user ?? defaultUserDetails();
  const meta = game.metadata;
  const devices = Object.values(game.playtime.devices);
  const lastPlayed = devices
    .map((device) => device.lastPlayed)
    .filter((at): at is string => at !== null)
    .sort((a, b) => Date.parse(b) - Date.parse(a))[0];
  const providerSort = meta.sortTitle?.trim() ? meta.sortTitle : null;
  return {
    title: game.title,
    sortTitle: user.sortTitle ?? providerSort ?? game.title,
    releasedOn: user.releasedOn ?? meta.releasedOn?.slice(0, 10) ?? null,
    developers: user.developers ?? meta.developers,
    publishers: user.publishers ?? meta.publishers ?? [],
    genres: user.genres ?? meta.genres,
    tags: user.tags ?? meta.tags ?? [],
    description: user.description ?? meta.description,
    completionStatus: user.completionStatus,
    hidden: user.hidden,
    favorite: user.favorite,
    playtimeSeconds:
      user.playtimeSecondsOverride ?? devices.reduce((sum, device) => sum + device.seconds, 0),
    playCount: user.playCountOverride ?? devices.reduce((sum, device) => sum + device.sessions, 0),
    lastPlayed: user.lastPlayedOverride ?? lastPlayed ?? null,
    icon: image(user.icon, game, 'Icon'),
    cover: image(user.cover, game, 'Poster'),
    background: image(user.background, game, 'Hero'),
    logo: logo(user.logo, game),
    screenshots: screenshots(user, game),
    trailers: trailers(user, game),
  };
}
