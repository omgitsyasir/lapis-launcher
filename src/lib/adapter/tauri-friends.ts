// The live profile and friends: not wired yet. Every call refuses with `identity.unavailable`
// until the P9 core pin. The core calls that will back each method:
//   myDocuments -> my_documents          setProfile -> set_profile        setAvatar -> set_avatar
//   clearAvatar -> clear_avatar          avatar -> avatar
//   identitySettings -> identity_settings   setIdentitySettings -> set_identity_settings
//   friends -> friends                   friendDocuments -> friend_documents
//   createInvite -> create_invite        invites -> invites               cancelInvite -> cancel_invite
//   acceptInvite -> accept_invite        acceptFriend -> accept_friend    removeFriend -> remove_friend
//   blockFriend -> block                 unblockFriend -> unblock         setFriendNickname -> set_nickname
//   storeIdCollisions -> store_id_collisions   acceptRotation -> accept_rotation

import type { FriendsApi } from '../friends-types';
import type { ProfileApi } from '../profile-types';
import { unavailable } from './tauri-user-identity.ts';

export const tauriFriends: ProfileApi & FriendsApi = {
  myDocuments: unavailable,
  setProfile: unavailable,
  setAvatar: unavailable,
  clearAvatar: unavailable,
  avatar: unavailable,
  identitySettings: unavailable,
  setIdentitySettings: unavailable,
  friends: unavailable,
  friendDocuments: unavailable,
  createInvite: unavailable,
  invites: unavailable,
  cancelInvite: unavailable,
  acceptInvite: unavailable,
  acceptFriend: unavailable,
  removeFriend: unavailable,
  blockFriend: unavailable,
  unblockFriend: unavailable,
  setFriendNickname: unavailable,
  storeIdCollisions: unavailable,
  acceptRotation: unavailable,
};
