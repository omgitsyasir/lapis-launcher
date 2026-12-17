// The mock's cast of friends. Every name is invented (no real person, no public figure) and no
// id is written down: `userIdFor` derives each from the person's key.

import type { FriendState } from '../friends-types';

/** FNV-1a, 32 bit: the mock's stand-in for BLAKE3 (documented as not a real hash). */
export function fnv(input: string | Uint8Array): number {
  const bytes = typeof input === 'string' ? new TextEncoder().encode(input) : input;
  let hash = 0x811c9dc5;
  for (const byte of bytes) hash = Math.imul(hash ^ byte, 0x01000193) >>> 0;
  return hash;
}

export const fnvHex = (input: string | Uint8Array): string => fnv(input).toString(16).padStart(8, '0');

const ALPHABET = 'abcdefghijklmnopqrstuvwxyz234567';

/** A deterministic 52-character lower-case Base32 id from a small seeded generator. */
export function userIdFor(key: string): string {
  let state = fnv(`user:${key}`) || 1;
  let out = '';
  for (let i = 0; i < 52; i++) {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    out += ALPHABET[(state >>> 27) & 31];
  }
  return out;
}

export interface Person {
  key: string;
  name: string;
  state: FriendState;
  nickname?: string;
  online: boolean;
  /** Playing a library game right now (online is true). */
  inGame: boolean;
  /** How long ago they were last seen, when offline. */
  seenAgoMs: number | null;
  viaRelay: boolean;
  status: string;
  /** Index into ACCENT_SWATCHES. */
  accent: number;
  avatar: boolean;
  /** No profile document at all yet (a request we sent that nobody answered). */
  noDocuments?: boolean;
  /** When their device list was created, for the collision rule. */
  deviceListMs: number;
}

const HOUR = 3_600_000;
const DAY = 24 * HOUR;
const LONG_STATUS = 'Collecting every lantern in every lighthouse I can find, one cosy evening at a time. Ask me about the wonky bridge in the third marsh level, and bring snacks for the long runs.';

export const CAST: Person[] = [
  { key: 'wren-a', name: 'Wren Alderfield', state: 'friend', online: true, inGame: true, seenAgoMs: null, viaRelay: false, status: 'Chasing the last few achievements.', accent: 0, avatar: true, deviceListMs: Date.UTC(2026, 5, 2) },
  { key: 'wren-b', name: 'Wren Alderfield', state: 'friend', online: false, inGame: false, seenAgoMs: 3 * DAY, viaRelay: false, status: 'Back on the weekend.', accent: 1, avatar: true, deviceListMs: Date.UTC(2026, 6, 14) },
  { key: 'pip', name: 'Pip Lanternwright', state: 'friend', online: true, inGame: false, seenAgoMs: null, viaRelay: false, status: 'Private run, shh.', accent: 3, avatar: true, deviceListMs: Date.UTC(2026, 3, 9) },
  { key: 'orla', name: 'Orla Brindlecombe', state: 'friend', nickname: 'Cousin O', online: false, inGame: false, seenAgoMs: 2 * HOUR, viaRelay: true, status: 'Tea first, games second.', accent: 5, avatar: true, deviceListMs: Date.UTC(2026, 1, 20) },
  { key: 'tamsin', name: 'Tamsin Quillfeather', state: 'friend', online: true, inGame: false, seenAgoMs: null, viaRelay: false, status: LONG_STATUS.slice(0, 140), accent: 6, avatar: false, deviceListMs: Date.UTC(2026, 8, 1) },
  { key: 'juno', name: 'Juno Marshwick', state: 'incoming', online: false, inGame: false, seenAgoMs: null, viaRelay: false, status: 'Hello! We met at the lantern fair.', accent: 2, avatar: true, deviceListMs: Date.UTC(2026, 9, 3) },
  { key: 'bram', name: 'Bram Kettleby', state: 'outgoing', online: false, inGame: false, seenAgoMs: null, viaRelay: false, status: '', accent: 4, avatar: false, noDocuments: true, deviceListMs: Date.UTC(2026, 9, 5) },
  { key: 'odette', name: 'Odette Fennimore', state: 'blocked', online: false, inGame: false, seenAgoMs: 40 * DAY, viaRelay: false, status: '', accent: 7, avatar: false, deviceListMs: Date.UTC(2026, 0, 8) },
];

/**
 * Whose devices this PC has seen since it started (`FriendDto.devices[].direct`). The others are
 * either peers here but not seen yet (the first Wren) or not peers of this PC (Pip, the second Wren).
 */
export const SEEN_DIRECT: ReadonlySet<string> = new Set(['tamsin', 'orla', 'fennick']);

/** Arrives as an incoming request with `?friends=incoming`. */
export const SORREL: Person = {
  key: 'sorrel', name: 'Sorrel Vane', state: 'incoming', online: false, inGame: false, seenAgoMs: null,
  viaRelay: false, status: 'Saw your name on a leaderboard.', accent: 2, avatar: true, deviceListMs: Date.UTC(2026, 10, 1),
};

/** The one inviter the mock knows: accepting its invite adds an outgoing request, then a friend. */
export const FENNICK: Person = {
  key: 'fennick', name: 'Fennick Dray', state: 'outgoing', online: false, inGame: false, seenAgoMs: null,
  viaRelay: false, status: 'Glad you came.', accent: 1, avatar: true, deviceListMs: Date.UTC(2026, 10, 9),
};

/** The invite payload that works in the mock; anything else is invalid, expired or used. */
export const MOCK_INVITE_PAYLOAD = 'lapis-friend-fennick-dray';

const base64url = (text: string): string =>
  btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

/** Core's text form of a payload: `lapis://friend?v=1&i=<base64url(payload)>`. */
export const inviteText = (payload: string): string => `lapis://friend?v=1&i=${base64url(payload)}`;

/** The payload inside text or a raw payload; null when the text is a link that cannot be read. */
export function inviteFrom(input: string): string | null {
  const text = input.trim();
  if (!text.startsWith('lapis://')) return text;
  const encoded = /[?&]i=([\w-]+)/.exec(text)?.[1];
  if (!encoded) return null;
  try {
    return atob(encoded.replace(/-/g, '+').replace(/_/g, '/'));
  } catch {
    return null;
  }
}
