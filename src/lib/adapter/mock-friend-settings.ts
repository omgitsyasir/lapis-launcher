// The mock's friend settings (core `friend_settings`): device-local, so they reset on reload.

import type { FriendSettings, FriendsApi } from '../friends-types';

export function createMockFriendSettings(): Pick<FriendsApi, 'friendSettings' | 'setFriendSettings'> {
  const settings: FriendSettings = { toastsInGame: true };
  return {
    friendSettings: async () => ({ ...settings }),
    setFriendSettings: async (changes) => void Object.assign(settings, changes),
  };
}
