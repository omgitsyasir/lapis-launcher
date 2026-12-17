// The mock's friend documents, built from the LIBRARY: a friend plays a game you have, their
// stats list about two thirds of your library, and their rare achievements come from the real
// store data. An empty library gives friends who are online with no games and no stats.

import { fnv, fnvHex, userIdFor, type Person } from './friend-people.ts';
import type { FriendDocuments } from '../friends-types';
import type { GameDetails } from '../media-types';
import type { StatsDoc, StatsGame } from '../profile-types';
import { ACCENT_SWATCHES } from '../styles/accents.ts';
import { avatarPng } from '../styles/avatar-art.ts';
import type { GameEntity } from '../types';

const MAX_GAMES = 200;
const MAX_RECENT = 10;
const RARE_PERCENT = 8;

export interface AvatarArt {
  hash: string;
  bytes: Uint8Array;
}

/** A friend's avatar and its (mock) hash; null when the person has none. */
export function avatarFor(person: Person): AvatarArt | null {
  if (!person.avatar) return null;
  const bytes = avatarPng(fnv(`avatar:${person.key}`));
  return { hash: fnvHex(bytes), bytes };
}

const roll = (key: string): number => (fnv(key) % 10_000) / 10_000;

function statsFor(owner: string, games: GameEntity[], details: Map<string, GameDetails>, now: number): StatsDoc {
  const chosen = games.filter((game) => roll(`${owner}:has:${game.canonicalId}`) < 2 / 3).slice(0, MAX_GAMES);
  const list: StatsGame[] = chosen.map((game) => {
    const found = details.get(game.canonicalId)?.achievements ?? [];
    const total = found.length || 20 + (fnv(`${owner}:total:${game.canonicalId}`) % 41);
    const unlocked = Math.floor(roll(`${owner}:unlocked:${game.canonicalId}`) * (total + 1));
    const rare = found
      .filter((item) => item.percent !== null && item.percent <= RARE_PERCENT)
      .filter((item) => roll(`${owner}:rare:${game.canonicalId}:${item.id}`) < 0.5)
      .slice(0, 3)
      .map((item) => ({ id: item.id, name: item.name, percent: item.percent ?? 0 }));
    return {
      canonicalId: game.canonicalId,
      name: game.title,
      seconds: 600 + (fnv(`${owner}:seconds:${game.canonicalId}`) % 400_000),
      lastPlayedMs: now - (fnv(`${owner}:last:${game.canonicalId}`) % (60 * 86_400_000)),
      achievements: { unlocked, total },
      ...(rare.length ? { rare } : {}),
    };
  });
  list.sort((a, b) => b.seconds - a.seconds);
  const recent = [...list].sort((a, b) => (b.lastPlayedMs ?? 0) - (a.lastPlayedMs ?? 0)).slice(0, MAX_RECENT);
  return {
    version: '1',
    issuedAtMs: now,
    totalSeconds: list.reduce((sum, game) => sum + game.seconds, 0),
    games: list,
    recent: recent.map((game) => game.canonicalId),
  };
}

/** The installed game this person is playing: a different one per person, from the library. */
export function gameOf(person: Person, games: GameEntity[]): GameEntity | null {
  const installed = games.filter((game) => game.state === 'Installed' || game.state === 'Running');
  if (installed.length === 0) return null;
  return installed[fnv(`game:${person.key}`) % installed.length] ?? null;
}

/** Everything the mock knows of one person. `steamId` is the account id their profile carries. */
export function friendDocs(
  person: Person,
  games: GameEntity[],
  details: Map<string, GameDetails>,
  now: number,
  options: { online?: boolean; steamId?: string } = {},
): FriendDocuments {
  if (person.noDocuments) return { viaRelay: false };
  const art = avatarFor(person);
  const profile: NonNullable<FriendDocuments['profile']> = {
    version: '1',
    issuedAtMs: now,
    displayName: person.name,
    statusText: person.status,
    ...(art ? { avatar: { hash: art.hash, format: 'png' as const, size: art.bytes.length } } : {}),
    accent: ACCENT_SWATCHES[person.accent % ACCENT_SWATCHES.length]?.hex,
    storeIds: [{ namespace: 'steam', id: options.steamId ?? String(1_000_000 + (fnv(userIdFor(person.key)) % 3_000_000_000)) }],
    relay: { profile: true, stats: true },
  };
  if (person.state === 'incoming' || person.state === 'outgoing') return { profile, viaRelay: false };
  const online = options.online ?? person.online;
  const game = online && person.inGame ? gameOf(person, games) : null;
  return {
    profile,
    presence: {
      version: '1',
      issuedAtMs: now,
      state: game ? 'inGame' : 'online',
      ...(game ? { game: { canonicalId: game.canonicalId, name: game.title } } : {}),
      lastSeenMs: online ? now : now - (person.seenAgoMs ?? 0),
      devices: [{ type: person.key.length % 2 ? 'desktop' : 'laptop', state: online ? 'online' : 'offline' }],
    },
    stats: statsFor(person.key, games, details, now),
    updatedAtMs: now,
    viaRelay: person.viaRelay,
  };
}

/** MY stats from real playtime (seconds summed over devices) and real unlocked flags. */
export function ownStats(games: GameEntity[], details: Map<string, GameDetails>, now: number): StatsDoc {
  const played = games
    .map((game) => ({
      game,
      seconds: Object.values(game.playtime.devices).reduce((sum, device) => sum + device.seconds, 0),
    }))
    .filter((entry) => entry.seconds > 0)
    .sort((a, b) => b.seconds - a.seconds)
    .slice(0, MAX_GAMES);
  const list: StatsGame[] = played.map(({ game, seconds }) => {
    const found = details.get(game.canonicalId)?.achievements ?? [];
    const lastPlayed = Object.values(game.playtime.devices)
      .map((device) => (device.lastPlayed ? Date.parse(device.lastPlayed) : 0))
      .reduce((a, b) => Math.max(a, b), 0);
    return {
      canonicalId: game.canonicalId,
      name: game.title,
      seconds,
      ...(lastPlayed > 0 ? { lastPlayedMs: lastPlayed } : {}),
      ...(found.length ? { achievements: { unlocked: found.filter((item) => item.unlocked).length, total: found.length } } : {}),
    };
  });
  const recent = [...list].sort((a, b) => (b.lastPlayedMs ?? 0) - (a.lastPlayedMs ?? 0)).slice(0, MAX_RECENT);
  return {
    version: '1',
    issuedAtMs: now,
    totalSeconds: list.reduce((sum, game) => sum + game.seconds, 0),
    games: list,
    recent: recent.map((game) => game.canonicalId),
  };
}
