// The mock's own profile: in memory, with the engine's checks (contract P9-core-02) and its
// error codes. Avatars are kept by a mock hash (FNV, NOT BLAKE3).

import { checkAvatar } from '../avatar-check.ts';
import type { GameDetails } from '../media-types';
import { fnvHex } from '../mock/friend-people.ts';
import { ownStats } from '../mock/friend-docs.ts';
import {
  MAX_NAME_CHARS, MAX_STATUS_CHARS,
  type AvatarRef, type IdentitySettings, type MyDocuments, type ProfileApi, type ProfileDoc, type ProfileInput,
} from '../profile-types.ts';
import { isAccent } from '../styles/accents.ts';
import type { EngineError, GameEntity } from '../types';
import type { StoreIdEntry } from '../user-identity-types';
import { FIXTURE_CREATED_AT } from '../mock/identity-fixtures.ts';

export interface MockProfileOptions {
  isReady: () => Promise<boolean>;
  games: () => GameEntity[];
  details: () => Map<string, GameDetails>;
  /** The user's synced store ids, for the profile's `storeIds`. */
  storeIds: () => Promise<StoreIdEntry[]>;
  /** Avatars of other people that `avatar(hash)` also serves. */
  otherAvatar?: (hash: string) => Uint8Array | null;
  now?: () => number;
}

const fail = (code: string, message: string, data?: unknown): never => {
  throw { code, message, ...(data === undefined ? {} : { data }) } satisfies EngineError;
};

/** Length in Unicode code points, never UTF-16 units. */
export const codePoints = (text: string): number => [...text].length;

export function createMockProfile(options: MockProfileOptions): {
  api: ProfileApi;
  setName: (name: string) => void;
} {
  const now = options.now ?? Date.now;
  let displayName = 'Player';
  let statusText = '';
  let accent: string | undefined;
  let avatar: AvatarRef | undefined;
  const avatars = new Map<string, Uint8Array>();
  let version = 1;
  let settings: IdentitySettings = { deviceVisibility: 'type', relay: { profile: true, stats: true } };

  const needReady = async (): Promise<void> => {
    if (!(await options.isReady())) fail('identity.none', 'Set up your identity first.');
  };

  const paths = (input: ProfileInput): string[] => {
    const bad: string[] = [];
    const name = input.displayName.trim();
    if (codePoints(name) < 1 || codePoints(name) > MAX_NAME_CHARS) bad.push('/displayName');
    if (codePoints(input.statusText ?? '') > MAX_STATUS_CHARS) bad.push('/statusText');
    if (input.accent !== undefined && !isAccent(input.accent)) bad.push('/accent');
    return bad;
  };

  const api: ProfileApi = {
    myDocuments: async (): Promise<MyDocuments> => {
      await needReady();
      const at = now();
      const profile: ProfileDoc = {
        version: String(version),
        issuedAtMs: Date.parse(FIXTURE_CREATED_AT),
        displayName,
        statusText,
        ...(avatar ? { avatar: { ...avatar } } : {}),
        ...(accent ? { accent } : {}),
        storeIds: await options.storeIds(),
        relay: { ...settings.relay },
      };
      return structuredClone({
        profile,
        presence: { version: String(version), issuedAtMs: at, state: 'online' as const, lastSeenMs: at },
        stats: ownStats(options.games(), options.details(), at),
        publishedAtMs: at,
      });
    },
    setProfile: async (input) => {
      await needReady();
      const bad = paths(input);
      if (bad.length > 0) fail('document.invalid', 'That profile is not valid.', { paths: bad });
      displayName = input.displayName.trim();
      statusText = input.statusText ?? '';
      accent = input.accent;
      version += 1;
    },
    setAvatar: async (bytes) => {
      await needReady();
      const checked = checkAvatar(bytes);
      if (!checked.ok) fail('avatar.invalid', `That picture was refused (${checked.reason}).`);
      const hash = fnvHex(bytes);
      avatars.set(hash, new Uint8Array(bytes));
      const format = checked.ok ? checked.format : 'png';
      avatar = { hash, format, size: bytes.length };
      version += 1;
      return { ...avatar, width: checked.ok ? checked.width : 0, height: checked.ok ? checked.height : 0 };
    },
    clearAvatar: async () => {
      await needReady();
      avatar = undefined;
      version += 1;
    },
    avatar: async (hash) => {
      await needReady();
      const found = avatars.get(hash) ?? options.otherAvatar?.(hash);
      if (!found) fail('avatar.unknown', 'No such avatar.');
      return new Uint8Array(found ?? []);
    },
    identitySettings: async () => {
      await needReady();
      return structuredClone(settings);
    },
    setIdentitySettings: async (changes) => {
      await needReady();
      settings = {
        deviceVisibility: changes.deviceVisibility ?? settings.deviceVisibility,
        relay: { ...settings.relay, ...changes.relay },
      };
      return structuredClone(settings);
    },
  };

  return { api, setName: (name) => void (displayName = name.trim() || displayName) };
}
