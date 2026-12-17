// The live friends calls. Core 0.1.0-beta.11 reads a friend's documents and accepts a key
// rotation; the rest waits for 0.1.0-beta.12 and invokes nothing (core-gate.ts).

import { invoke } from '@tauri-apps/api/core';

import { needsBeta12 } from '../core-gate.ts';
import type { FriendsApi } from '../friends-types';
import { toFriendDocuments } from './tauri-documents-map.ts';

export const tauriFriends: FriendsApi = {
  friends: needsBeta12,
  friendDocuments: async (userId) => toFriendDocuments(await invoke('friend_documents', { userId })),
  createInvite: needsBeta12,
  invites: needsBeta12,
  cancelInvite: needsBeta12,
  acceptInvite: needsBeta12,
  acceptFriend: needsBeta12,
  removeFriend: needsBeta12,
  blockFriend: needsBeta12,
  unblockFriend: needsBeta12,
  setFriendNickname: needsBeta12,
  storeIdCollisions: needsBeta12,
  acceptRotation: (oldUserId, newUserId) => invoke('accept_rotation', { oldUserId, newUserId }),
  friendSettings: needsBeta12,
  setFriendSettings: needsBeta12,
};
