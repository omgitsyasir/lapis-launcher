// What a game shows: the player's override, else the provider's or ledger's value.
// Mirrors lapis-domain `EffectiveDetails::of`. Pure, so node --test can load it.

import type { ArtworkImage } from './artwork-types';
import type { GameEntity } from './types';
import { defaultUserDetails } from './user-types.ts';
import type { EffectiveDetails, MediaOverride } from './user-types';

type Kind = 'Icon' | 'Poster' | 'Hero';

function image(over: MediaOverride | null, game: GameEntity, kind: Kind): ArtworkImage | null {
  if (over) {
    const base = { kind, localPath: null, remoteUrl: null, sortOrder: 0 };
    return over.kind === 'local'
      ? { ...base, localPath: over.path }
      : { ...base, remoteUrl: over.url };
  }
  const found = game.artwork.images
    .filter((item) => item.kind === kind)
    .sort((a, b) => a.sortOrder - b.sortOrder)[0];
  return found ?? null;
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
  };
}
