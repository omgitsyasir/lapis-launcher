import { invoke } from '@tauri-apps/api/core';
import type { StorageApi } from '../storage-types';

/** The Tauri half of StorageApi: each clean-up is one command, then the sizes are read again
 *  (from the walk the clean-up invalidated) and handed back. */
export const tauriStorage: StorageApi = {
  storageUsage: (refresh) => invoke('storage_usage', { refresh: refresh ?? false }),
  clearStorage: async (category) => {
    if (category === 'media') await invoke('clear_media_cache');
    else if (category === 'snapshots') await invoke('prune_snapshots');
    else await invoke('remove_finished_transfers');
    return invoke('storage_usage', { refresh: false });
  },
};
