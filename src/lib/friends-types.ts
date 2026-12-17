// The friend shapes of contract p9-identity-friends.md (P9-core-03 and the host-facing details
// of P9-core-02/03). Times are epoch milliseconds. The user's own documents are in profile-types.ts.

import type { GameRef, PresenceDoc, ProfileDoc, StatsDoc } from './profile-types';

export type FriendState = 'outgoing' | 'incoming' | 'friend' | 'blocked';

export interface FriendDevice {
  deviceId: string;
  transportIds: { kind: string; id: string }[];
}

export interface FriendDto {
  userId: string;
  /** The first 4 characters of the user id, upper-case. */
  fingerprint: string;
  state: FriendState;
  nickname?: string;
  displayName?: string;
  avatarHash?: string;
  /** From a direct message in the last 5 minutes. */
  online: boolean;
  lastSeenMs?: number;
  inGame?: GameRef;
  addedAtMs: number;
  /** A key rotation the friend announced, kept until `acceptRotation`. */
  pendingRotation?: { newUserId: string; atMs: number };
  devices: FriendDevice[];
}

export interface FriendDocuments {
  /** A pending friend has the profile from their `hello` and nothing else. */
  profile?: ProfileDoc;
  presence?: PresenceDoc;
  stats?: StatsDoc;
  updatedAtMs?: number;
  viaRelay: boolean;
}

/** `text` is core's link form, `lapis://friend?v=1&i=<base64url(payload)>`; the launcher never builds it. */
export interface Invite {
  inviteId: string;
  payload: string;
  text: string;
  expiresAtMs: number;
}

export interface InviteSummary {
  inviteId: string;
  createdAtMs: number;
  expiresAtMs: number;
}

export interface StoreIdCollision {
  namespace: string;
  friendUserId: string;
  shouldChange: boolean;
}

export const MIN_INVITE_TTL_SECONDS = 60;
export const MAX_INVITE_TTL_SECONDS = 604_800;

export interface FriendsApi {
  /** Core `friends()`. */
  friends(): Promise<FriendDto[]>;
  /** Core `friend_documents(user_id)`. Errors: `friends.unknown`, `friends.blocked`. */
  friendDocuments(userId: string): Promise<FriendDocuments>;
  /** Core `create_invite(ttl_seconds)`, 60 s to 7 days. Errors: `invite.invalid` (`data.paths`), `friends.noTransport`. */
  createInvite(ttlSeconds: number): Promise<Invite>;
  /** Core `invites()`: the open invites. */
  invites(): Promise<InviteSummary[]>;
  /** Core `cancel_invite(invite_id)`. */
  cancelInvite(inviteId: string): Promise<void>;
  /** Core `accept_invite(text or payload)`: resolves the inviter's user id. Errors: `invite.*`, `friends.blocked`, `friends.noTransport`. */
  acceptInvite(textOrPayload: string): Promise<string>;
  /** Core `accept_friend(user_id)`. */
  acceptFriend(userId: string): Promise<void>;
  /** Core `remove_friend(user_id)`. */
  removeFriend(userId: string): Promise<void>;
  /** Core `block(user_id)`. */
  blockFriend(userId: string): Promise<void>;
  /** Core `unblock(user_id)`: the record is deleted. */
  unblockFriend(userId: string): Promise<void>;
  /** Core `set_nickname(user_id, nickname?)`. */
  setFriendNickname(userId: string, nickname: string | null): Promise<void>;
  /** Core `store_id_collisions()`. */
  storeIdCollisions(): Promise<StoreIdCollision[]>;
  /**
   * Core `accept_rotation(old_user_id, new_user_id)`: re-keys the record to the new user id, the
   * one the user was shown. Errors: `friends.unknown`, `friends.rotationMismatch`.
   */
  acceptRotation(oldUserId: string, newUserId: string): Promise<void>;
}
