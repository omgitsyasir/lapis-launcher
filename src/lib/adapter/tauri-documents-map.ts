// Core serializes an absent field as null; the window's shapes leave it out. Pure.

import type { FriendDocuments } from '../friends-types';
import type { MyDocuments } from '../profile-types';

/** A copy of a wire value without its null fields, at any depth. */
export function withoutNulls<T>(value: T): T {
  if (Array.isArray(value)) return value.map((item) => withoutNulls(item)) as T;
  if (value === null || typeof value !== 'object') return value;
  const present = Object.entries(value).filter(([, field]) => field !== null);
  return Object.fromEntries(present.map(([key, field]) => [key, withoutNulls(field)])) as T;
}

/** `my_documents`: profile, presence, publishedAtMs and what is inside them may be null. */
export const toMyDocuments = (wire: unknown): MyDocuments => withoutNulls(wire as MyDocuments);

/**
 * `friend_documents`: profile (avatar as `avatarHash`), presence, stats (each with `receivedAtMs`),
 * updatedAtMs and what is inside them may be null.
 */
export const toFriendDocuments = (wire: unknown): FriendDocuments => withoutNulls(wire as FriendDocuments);
