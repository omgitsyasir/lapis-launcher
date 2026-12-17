// View rows: the only place friend core shapes become what components read. Names are
// untrusted text, colours are untrusted until checked.

import { relativeTime } from './cloud-status.ts';
import type { FriendDocuments, FriendDto, FriendState } from './friends-types';
import { isAccent } from './styles/accents.ts';

/** Strips control characters and bidi override/isolate characters, then trims. */
export function cleanText(text: string): string {
  return text
    // eslint-disable-next-line no-control-regex
    .replace(/[\u0000-\u001f\u007f-\u009f\u061c\u200e\u200f\u2028-\u202e\u2066-\u2069]/g, '')
    .trim();
}

export const fingerprintOf = (userId: string): string => userId.slice(0, 4).toUpperCase();

/** An untrusted colour reaches a style attribute only when it is one of the known shape. */
export const safeAccent = (value: unknown): string | null => (isAccent(value) ? value : null);

export type Presence = 'online' | 'inGame' | 'away';

/** What "online" means: core's rule, shown on the presence text. */
export const ONLINE_HINT = 'Connected now, or heard from in the last 5 minutes';

/**
 * The ONE constant that sets list order. This order is the conductor's ruling: in game first
 * (it surfaces "join them" moments), then online, then offline by last seen.
 */
export const PRESENCE_ORDER: Presence[] = ['inGame', 'online', 'away'];

export interface FriendRow {
  userId: string;
  state: FriendState;
  name: string;
  nickname: string | null;
  label: string;
  fingerprint: string;
  showFingerprint: boolean;
  statusText: string;
  accent: string | null;
  avatarHash: string | null;
  pendingRotation: { newUserId: string; atMs: number } | null;
  presence: Presence;
  game: string | null;
  lastSeenMs: number | null;
  lastSeenText: string;
  updatedAtMs: number | null;
  viaRelay: boolean;
  deviceTypes: string[];
}

const NEW_FRIEND = 'New friend';
const SHARED_STATES: FriendState[] = ['friend', 'incoming', 'outgoing'];

function lastSeenText(presence: Presence, game: string | null, lastSeenMs: number | null, now: number): string {
  if (presence === 'inGame') return `In game: ${game ?? ''}`.trim();
  if (presence === 'online') return 'Online';
  return lastSeenMs === null ? 'Not seen yet' : `Last seen ${relativeTime(new Date(lastSeenMs).toISOString(), now)}`;
}

function rowFor(friend: FriendDto, docs: FriendDocuments | undefined, now: number): FriendRow {
  const profile = docs?.profile;
  const name = cleanText(friend.displayName ?? profile?.displayName ?? '') || NEW_FRIEND;
  const nickname = friend.nickname ? cleanText(friend.nickname) || null : null;
  const inGame = friend.online && friend.inGame;
  const presence: Presence = inGame ? 'inGame' : friend.online ? 'online' : 'away';
  const game = inGame ? cleanText(friend.inGame?.name ?? '') || null : null;
  const lastSeenMs = friend.lastSeenMs ?? docs?.presence?.lastSeenMs ?? null;
  const rotation = friend.pendingRotation;
  return {
    userId: friend.userId,
    state: friend.state,
    name,
    nickname,
    label: nickname ?? name,
    fingerprint: friend.fingerprint || fingerprintOf(friend.userId),
    showFingerprint: friend.state === 'incoming' || friend.state === 'outgoing',
    statusText: cleanText(profile?.statusText ?? ''),
    accent: safeAccent(profile?.accent),
    avatarHash: friend.avatarHash ?? profile?.avatarHash ?? null,
    pendingRotation: rotation ? { newUserId: rotation.newUserId, atMs: rotation.atMs } : null,
    presence,
    game,
    lastSeenMs,
    lastSeenText: lastSeenText(presence, game, lastSeenMs, now),
    updatedAtMs: docs?.updatedAtMs ?? null,
    viaRelay: docs?.viaRelay ?? false,
    deviceTypes: (docs?.presence?.devices ?? []).map((item) => cleanText(item.type ?? '')).filter(Boolean),
  };
}

export function rowsFrom(
  friends: FriendDto[],
  docs: ReadonlyMap<string, FriendDocuments>,
  now: number,
): FriendRow[] {
  const rows = friends.map((friend) => rowFor(friend, docs.get(friend.userId), now));
  const seen = new Map<string, number>();
  const key = (row: FriendRow) => row.label.trim().toLowerCase();
  for (const row of rows) {
    if (SHARED_STATES.includes(row.state)) seen.set(key(row), (seen.get(key(row)) ?? 0) + 1);
  }
  return rows.map((row) => ({
    ...row,
    showFingerprint:
      row.showFingerprint || (SHARED_STATES.includes(row.state) && (seen.get(key(row)) ?? 0) > 1),
  }));
}

export function sortFriendRows(rows: FriendRow[]): FriendRow[] {
  const byLabel = (a: FriendRow, b: FriendRow) => a.label.toLowerCase().localeCompare(b.label.toLowerCase());
  return [...rows].sort((a, b) => {
    const order = PRESENCE_ORDER.indexOf(a.presence) - PRESENCE_ORDER.indexOf(b.presence);
    if (order !== 0) return order;
    if (a.presence === 'away') {
      const seen = (b.lastSeenMs ?? -1) - (a.lastSeenMs ?? -1);
      if (seen !== 0) return seen;
    }
    return byLabel(a, b);
  });
}

export interface GroupedRows {
  friends: FriendRow[];
  incoming: FriendRow[];
  outgoing: FriendRow[];
  blocked: FriendRow[];
}

export function groupRows(rows: FriendRow[]): GroupedRows {
  const sorted = sortFriendRows(rows);
  const pick = (state: FriendState) => sorted.filter((row) => row.state === state);
  return { friends: pick('friend'), incoming: pick('incoming'), outgoing: pick('outgoing'), blocked: pick('blocked') };
}
