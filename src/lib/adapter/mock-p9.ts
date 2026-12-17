// The P9 half of the mock: the user identity, the profile and friends, and what the `?friends=`
// send flags ask of the mock p2p daemon. `mock.ts` spreads `api` and hands `send` to `createMockP2p`.

import { localAccountId } from '../store-id-migration.ts';
import type { GameDetails } from '../media-types';
import type { Identity } from '../play-types';
import type { EngineEvent, GameEntity } from '../types';
import type { UserIdentityApi } from '../user-identity-types';
import { friendsOptionsFromSearch } from './mock-friend-events.ts';
import { sendSeeds } from './mock-friend-send.ts';
import { createMockFriendsStack, type MockFriendsStack } from './mock-friends.ts';
import { createMockUserIdentity, identityOptionsFromSearch } from './mock-user-identity.ts';

export interface MockP9Options {
  emit: (event: EngineEvent) => void;
  games: () => GameEntity[];
  details: () => Map<string, GameDetails>;
  /** The Steam account emulated games see on this device. */
  steamIdentity: () => Promise<Identity>;
}

export function createMockP9(init: MockP9Options): {
  send: ReturnType<typeof sendSeeds>;
  api: UserIdentityApi & MockFriendsStack;
} {
  const { emit, games, details } = init;
  const search = typeof window === 'undefined' ? '' : window.location.search;
  const friendOptions = friendsOptionsFromSearch(search);
  const { api: userIdentity } = createMockUserIdentity({ emit, games, ...identityOptionsFromSearch(search) });
  // The profile and friends sit on the identity; its `setProfileName` also names the profile.
  const { api: friends } = createMockFriendsStack({
    emit,
    games,
    details,
    identity: userIdentity,
    ownSteamAccountId: async () => localAccountId(await init.steamIdentity().catch(() => null)) ?? '',
    options: friendOptions,
  });
  return { send: sendSeeds(friendOptions.send), api: { ...userIdentity, ...friends } };
}
