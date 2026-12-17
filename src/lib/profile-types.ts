// The user's own profile documents and settings (contract p9-identity-friends.md, P9-core-02):
// core shapes only. The friend shapes are in friends-types.ts.

import type { StoreIdEntry } from './user-identity-types';

/** Counted in Unicode code points, not UTF-16 units. */
export const MAX_NAME_CHARS = 64;
export const MAX_STATUS_CHARS = 140;

export type DeviceVisibility = 'type' | 'name' | 'hidden';

export interface RelaySettings {
  profile: boolean;
  stats: boolean;
}

/** Core settings `identity.deviceVisibility` and `identity.relay`. */
export interface IdentitySettings {
  deviceVisibility: DeviceVisibility;
  relay: RelaySettings;
}

export interface AvatarRef {
  /** BLAKE3 of the bytes (live). */
  hash: string;
  format: 'png' | 'webp';
  size: number;
}

/** What `set_avatar` answers. */
export interface AvatarInfo extends AvatarRef {
  width: number;
  height: number;
}

export interface ProfileDoc {
  /** Core's hybrid logical clock, as text. */
  version: string;
  issuedAtMs: number;
  displayName: string;
  statusText: string;
  avatar?: AvatarRef;
  accent?: string;
  storeIds: StoreIdEntry[];
  relay: RelaySettings;
}

export interface GameRef {
  canonicalId: string;
  name: string;
}

export interface PresenceDoc {
  version: string;
  issuedAtMs: number;
  state: 'online' | 'inGame';
  game?: GameRef;
  lastSeenMs: number;
  devices?: { type?: string; name?: string; state: string; game?: GameRef }[];
}

export interface StatsGame {
  canonicalId: string;
  name: string;
  seconds: number;
  lastPlayedMs?: number;
  achievements?: { unlocked: number; total: number };
  rare?: { id: string; name: string; percent: number }[];
}

export interface StatsDoc {
  version: string;
  issuedAtMs: number;
  totalSeconds: number;
  games: StatsGame[];
  /** Canonical ids, at most 10. */
  recent: string[];
}

export interface MyDocuments {
  profile?: ProfileDoc;
  presence?: PresenceDoc;
  /** Always present once the identity is ready, possibly with no games. */
  stats: StatsDoc;
  publishedAtMs?: number;
}

/** A full replacement (core `set_profile`). `relay` lives in the identity settings, not here. */
export interface ProfileInput {
  displayName: string;
  statusText?: string;
  accent?: string;
}

export interface ProfileApi {
  /** Core `my_documents()`. */
  myDocuments(): Promise<MyDocuments>;
  /** Core `set_profile(ProfileInput)`. Errors: `document.invalid` (`data.paths`), `identity.none`. */
  setProfile(input: ProfileInput): Promise<void>;
  /** Core `set_avatar(bytes)`: PNG or WebP, at most 256 KiB and 512 x 512. Errors: `avatar.invalid`. */
  setAvatar(bytes: Uint8Array): Promise<AvatarInfo>;
  /** Core `clear_avatar()`. */
  clearAvatar(): Promise<void>;
  /** Core `avatar(hash)`: the bytes of any avatar core holds, ours included. Errors: `avatar.unknown`. */
  avatar(hash: string): Promise<Uint8Array>;
  /** Core settings `identity.deviceVisibility` and `identity.relay`. */
  identitySettings(): Promise<IdentitySettings>;
  /** Core `set_setting` for the same keys; resolves to the stored result. */
  setIdentitySettings(changes: Partial<IdentitySettings>): Promise<IdentitySettings>;
}
