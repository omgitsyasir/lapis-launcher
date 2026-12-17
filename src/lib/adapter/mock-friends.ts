// The mock's friends: the cast of mock/friend-people.ts, with the engine's error codes and the
// events it emits (contract P9-core-03 and the host-facing details). In memory.

import { devicesFor } from '../mock/friend-send.ts';
import { FIXTURE_CREATED_AT } from '../mock/identity-fixtures.ts';
import { avatarFor, friendDocs } from '../mock/friend-docs.ts';
import {
  CAST, FENNICK, MOCK_INVITE_PAYLOAD, SORREL, inviteFrom, inviteText, userIdFor, type Person,
} from '../mock/friend-people.ts';
import {
  MAX_INVITE_TTL_SECONDS, MIN_INVITE_TTL_SECONDS,
  type FriendDocuments, type FriendDto, type FriendState, type FriendsApi, type InviteSummary, type StoreIdCollision,
} from '../friends-types.ts';
import type { GameDetails } from '../media-types';
import { MAX_NAME_CHARS, type ProfileApi } from '../profile-types.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type { UserIdentityApi } from '../user-identity-types';
import {
  DEFAULT_ACCEPT_MS, DEFAULT_EVENT_MS, scheduleFriendEvents, type FriendsOptions, type FriendsScene,
} from './mock-friend-events.ts';
import { NO_SEND } from './mock-friend-send.ts';
import { codePoints, createMockProfile } from './mock-profile.ts';

export interface MockFriendsOptions {
  emit: (event: EngineEvent) => void;
  games: () => GameEntity[];
  details: () => Map<string, GameDetails>;
  identity: UserIdentityApi;
  /** This device's Steam account id as a decimal string. */
  ownSteamAccountId: () => Promise<string>;
  options: Partial<FriendsOptions>;
  now?: () => number;
}

interface Entry {
  person: Person;
  userId: string;
  state: FriendState;
  nickname?: string;
  online: boolean;
  addedAtMs: number;
  deviceListMs: number;
  /** The Steam account id this friend's profile carries, once it has been made to match mine. */
  steamId?: string;
  rotation?: { newUserId: string; atMs: number };
}

const fail = (code: string, message: string, data?: unknown): never => {
  throw { code, message, ...(data === undefined ? {} : { data }) } satisfies EngineError;
};

export type MockFriendsStack = ProfileApi & FriendsApi & Pick<UserIdentityApi, 'setProfileName'>;

export function createMockFriendsStack(init: MockFriendsOptions): { api: MockFriendsStack; dispose: () => void } {
  const { emit, identity } = init;
  const now = init.now ?? Date.now;
  const options: FriendsOptions = {
    empty: false, incoming: false, collision: false, collisionKeep: false, rotation: false,
    live: false, noTransport: false, send: NO_SEND, eventMs: DEFAULT_EVENT_MS, acceptMs: DEFAULT_ACCEPT_MS,
    ...init.options,
  };
  const records = new Map<string, Entry>();
  const timers = new Set<ReturnType<typeof setTimeout>>();
  const open = new Map<string, InviteSummary & { payload: string }>();
  let invitesMade = 0;

  const enroll = (person: Person, state: FriendState = person.state): Entry => {
    const record: Entry = {
      person, userId: userIdFor(person.key), state, online: person.online,
      addedAtMs: now() - 5 * 86_400_000, deviceListMs: person.deviceListMs, nickname: person.nickname,
    };
    records.set(record.userId, record);
    return record;
  };
  if (!options.empty) CAST.forEach((person) => enroll(person));

  const isReady = async (): Promise<boolean> => (await identity.userIdentity()).state === 'ready';
  const needReady = async (): Promise<void> => {
    if (!(await isReady())) fail('identity.none', 'Set up your identity first.');
  };
  const known = (userId: string): Entry => records.get(userId) ?? fail('friends.unknown', 'No such friend.');

  const docsOf = (record: Entry): FriendDocuments =>
    friendDocs(record.person, init.games(), init.details(), now(), { online: record.online, steamId: record.steamId });

  const profile = createMockProfile({
    isReady,
    games: init.games,
    details: init.details,
    storeIds: async () => (await identity.storeIds()).storeIds,
    otherAvatar: (hash) =>
      [...CAST, SORREL, FENNICK].map(avatarFor).find((art) => art?.hash === hash)?.bytes ?? null,
    now,
  });

  function dto(record: Entry): FriendDto {
    const docs = docsOf(record);
    const pending = record.state === 'incoming' || record.state === 'outgoing';
    const game = record.online ? docs.presence?.game : undefined;
    const lastSeenMs = pending ? undefined : record.online ? now() : docs.presence?.lastSeenMs;
    const avatar = avatarFor(record.person);
    return {
      userId: record.userId,
      fingerprint: record.userId.slice(0, 4).toUpperCase(),
      state: record.state,
      ...(record.nickname ? { nickname: record.nickname } : {}),
      ...(docs.profile ? { displayName: docs.profile.displayName } : {}),
      ...(avatar && docs.profile ? { avatarHash: avatar.hash } : {}),
      online: record.online,
      ...(lastSeenMs !== undefined ? { lastSeenMs } : {}),
      ...(game ? { inGame: { ...game } } : {}),
      addedAtMs: record.addedAtMs,
      ...(record.rotation ? { pendingRotation: { ...record.rotation } } : {}),
      devices: devicesFor(record.person.key, record.state, options.send),
    };
  }

  async function collisions(): Promise<StoreIdCollision[]> {
    const mine = await init.ownSteamAccountId();
    const me = await identity.userIdentity();
    const myCreated = Date.parse(FIXTURE_CREATED_AT);
    const out: StoreIdCollision[] = [];
    for (const entry of records.values()) {
      if (entry.state === 'blocked') continue;
      const id = docsOf(entry).profile?.storeIds.find((item) => item.namespace === 'steam')?.id;
      if (!id || id !== mine) continue;
      // The later device list changes; with equal dates the larger user id does.
      const larger = me.state === 'ready' && me.userId > entry.userId;
      out.push({
        namespace: 'steam',
        friendUserId: entry.userId,
        shouldChange: myCreated === entry.deviceListMs ? larger : myCreated > entry.deviceListMs,
      });
    }
    return out;
  }

  const later = (ms: number, run: () => void): void => {
    const timer = setTimeout(() => {
      timers.delete(timer);
      run();
    }, ms);
    timers.add(timer);
  };

  const byKey = (key: string): Entry | undefined => [...records.values()].find((item) => item.person.key === key);

  const scene: FriendsScene = {
    incoming: () => {
      const record = enroll(SORREL);
      emit({ type: 'friendRequestReceived', userId: record.userId, displayName: SORREL.name });
    },
    collision: async (keep) => {
      const record = byKey('wren-b');
      if (!record) return;
      record.steamId = await init.ownSteamAccountId();
      record.deviceListMs = keep ? Date.UTC(2027, 0, 1) : Date.UTC(2026, 6, 14);
      (await collisions()).forEach((item) => emit({ type: 'storeIdCollision', ...item }));
    },
    rotation: () => {
      const record = byKey('pip');
      if (!record) return;
      record.rotation = { newUserId: userIdFor('pip-new'), atMs: now() };
      emit({ type: 'identityRotationSeen', oldUserId: record.userId, newUserId: record.rotation.newUserId });
    },
    live: () => {
      const record = byKey('wren-b');
      if (!record) return;
      record.online = true;
      emit({ type: 'friendPresenceChanged', userId: record.userId, online: true });
      emit({ type: 'friendDocumentsChanged', userId: record.userId, kinds: ['presence', 'stats'] });
      // Core also reports a friend going offline when the 5-minute window lapses.
      const leaving = byKey('tamsin');
      if (!leaving) return;
      leaving.online = false;
      leaving.person = { ...leaving.person, seenAgoMs: 0 };
      emit({ type: 'friendPresenceChanged', userId: leaving.userId, online: false });
    },
  };
  const stop = scheduleFriendEvents(options, scene);

  const api: MockFriendsStack = {
    ...profile.api,
    setProfileName: async (displayName) => {
      await identity.setProfileName(displayName);
      profile.setName(displayName);
    },
    friends: async () => {
      await needReady();
      return [...records.values()].map(dto);
    },
    friendDocuments: async (userId) => {
      await needReady();
      const record = known(userId);
      if (record.state === 'blocked') fail('friends.blocked', 'You have blocked this person.');
      const docs = docsOf(record);
      return record.state === 'friend' ? docs : { ...(docs.profile ? { profile: docs.profile } : {}), viaRelay: false };
    },
    createInvite: async (ttlSeconds) => {
      await needReady();
      if (ttlSeconds < MIN_INVITE_TTL_SECONDS || ttlSeconds > MAX_INVITE_TTL_SECONDS) {
        fail('invite.invalid', 'An invitation lasts from 1 minute to 7 days.', { paths: ['/ttlSeconds'] });
      }
      if (options.noTransport) fail('friends.noTransport', 'No friends extension is running.');
      invitesMade += 1;
      const payload = `lapis-friend-own-${invitesMade}`;
      const createdAtMs = now();
      const summary = { inviteId: `invite-${invitesMade}`, createdAtMs, expiresAtMs: createdAtMs + ttlSeconds * 1000 };
      open.set(summary.inviteId, { ...summary, payload });
      return { inviteId: summary.inviteId, payload, text: inviteText(payload), expiresAtMs: summary.expiresAtMs };
    },
    invites: async () => {
      await needReady();
      return [...open.values()]
        .filter((item) => item.expiresAtMs > now())
        .map(({ inviteId, createdAtMs, expiresAtMs }) => ({ inviteId, createdAtMs, expiresAtMs }));
    },
    cancelInvite: async (inviteId) => {
      await needReady();
      open.delete(inviteId);
    },
    acceptInvite: async (textOrPayload) => {
      await needReady();
      if (options.noTransport) fail('friends.noTransport', 'No friends extension is running.');
      const payload = inviteFrom(textOrPayload);
      if (payload?.includes('expired')) fail('invite.expired', 'That invitation has expired.');
      if (payload?.includes('used')) fail('invite.used', 'That invitation was already used.');
      if (payload !== MOCK_INVITE_PAYLOAD) fail('invite.invalid', 'That invitation is not valid.');
      const existing = records.get(userIdFor(FENNICK.key));
      if (existing?.state === 'blocked') fail('friends.blocked', 'You have blocked this person.');
      if (existing) fail('invite.used', 'That invitation was already used.');
      const record = enroll(FENNICK, 'outgoing');
      record.addedAtMs = now();
      emit({ type: 'friendChanged', userId: record.userId, state: 'outgoing' });
      later(options.acceptMs, () => {
        if (records.get(record.userId)?.state !== 'outgoing') return;
        record.state = 'friend';
        emit({ type: 'friendChanged', userId: record.userId, state: 'friend' });
      });
      return record.userId;
    },
    acceptFriend: async (userId) => {
      await needReady();
      const record = known(userId);
      if (record.state !== 'incoming') return;
      record.state = 'friend';
      emit({ type: 'friendChanged', userId, state: 'friend' });
    },
    removeFriend: async (userId) => {
      await needReady();
      known(userId);
      records.delete(userId);
      emit({ type: 'friendChanged', userId, state: 'none' });
    },
    blockFriend: async (userId) => {
      await needReady();
      known(userId).state = 'blocked';
      emit({ type: 'friendChanged', userId, state: 'blocked' });
    },
    unblockFriend: async (userId) => {
      await needReady();
      if (known(userId).state !== 'blocked') fail('friends.unknown', 'That person is not blocked.');
      records.delete(userId);
      emit({ type: 'friendChanged', userId, state: 'none' });
    },
    setFriendNickname: async (userId, nickname) => {
      await needReady();
      const record = known(userId);
      const text = nickname?.trim() ?? '';
      if (codePoints(text) > MAX_NAME_CHARS) fail('document.invalid', 'A nickname is at most 64 characters.', { paths: ['/nickname'] });
      record.nickname = text || undefined;
      emit({ type: 'friendChanged', userId, state: record.state });
    },
    storeIdCollisions: async () => {
      await needReady();
      return collisions();
    },
    acceptRotation: async (oldUserId, newUserId) => {
      await needReady();
      const record = known(oldUserId);
      const pending = record.rotation ?? fail('friends.unknown', 'No key change is waiting for that person.');
      if (pending.newUserId !== newUserId) fail('friends.rotationMismatch', 'Their new ID is not the one shown.');
      records.delete(oldUserId);
      record.userId = newUserId;
      record.rotation = undefined;
      records.set(newUserId, record);
      emit({ type: 'friendRotated', oldUserId, newUserId });
    },
  };

  return {
    api,
    dispose: () => {
      stop();
      timers.forEach(clearTimeout);
      timers.clear();
    },
  };
}
