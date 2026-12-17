// The live profile: one command per call (contract p9-identity-friends.md, P9-core-02).

import { invoke } from '@tauri-apps/api/core';

import type { ProfileApi } from '../profile-types';
import { toMyDocuments } from './tauri-documents-map.ts';

export const tauriProfile: ProfileApi = {
  myDocuments: async () => toMyDocuments(await invoke('my_documents')),
  setProfile: async (input) => {
    await invoke('set_profile', { input });
  },
  setAvatar: (bytes) => invoke('set_avatar', { bytes: Array.from(bytes) }),
  clearAvatar: () => invoke('clear_avatar'),
  // The command answers raw bytes, not JSON.
  avatar: async (hash) => new Uint8Array(await invoke<ArrayBuffer>('avatar', { hash })),
  identitySettings: () => invoke('identity_settings'),
  setIdentitySettings: (changes) => invoke('set_identity_settings', { input: changes }),
};
