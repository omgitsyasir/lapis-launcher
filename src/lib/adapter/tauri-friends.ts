// The live friends calls. Store id collisions are not in core and invoke nothing (core-gate.ts).

import { invoke } from '@tauri-apps/api/core';

import { needsBeta12 } from '../core-gate.ts';
import type { FriendsApi } from '../friends-types';
import { toFriendDocuments } from './tauri-documents-map.ts';

export const tauriFriends: FriendsApi = {
  friends: () => invoke('friends'),
  friendDocuments: async (userId) => toFriendDocuments(await invoke('friend_documents', { userId })),
  createInvite: (ttlSeconds) => invoke('create_invite', { ttlSeconds }),
  invites: () => invoke('invites'),
  cancelInvite: (inviteId) => invoke('cancel_invite', { inviteId }),
  acceptInvite: (textOrPayload) => invoke('accept_invite', { invite: textOrPayload }),
  acceptFriend: (userId) => invoke('accept_friend', { userId }),
  removeFriend: (userId) => invoke('remove_friend', { userId }),
  blockFriend: (userId) => invoke('block_friend', { userId }),
  unblockFriend: (userId) => invoke('unblock_friend', { userId }),
  setFriendNickname: (userId, nickname) => invoke('set_friend_nickname', { userId, nickname }),
  storeIdCollisions: needsBeta12,
  friendSettings: () => invoke('friend_settings'),
  setFriendSettings: async (changes) => void (await invoke('set_friend_settings', { input: changes })),
};
