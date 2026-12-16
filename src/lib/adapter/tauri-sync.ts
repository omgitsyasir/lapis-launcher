import { invoke } from '@tauri-apps/api/core';
import type { SyncApi } from '../sync-types';
import type { GameEntity } from '../types';
import { withUrls } from './tauri-urls';

/** The Tauri half of SyncApi: one command per call, DTOs as core serializes them. */
export const tauriSync: SyncApi = {
  syncStatus: () => invoke('sync_status'),
  syncNow: (remoteId) => invoke('sync_now', { remoteId: remoteId ?? null }),
  listConflicts: (gameId) => invoke('list_conflicts', { gameId: gameId ?? null }),
  resolveConflict: (conflictId, choice) => invoke('resolve_conflict', { conflictId, choice }),
  devices: () => invoke('devices'),
  setDeviceName: (name) => invoke('set_device_name', { name }),
  forgetDevice: (deviceId) => invoke('forget_device', { deviceId }),
  saveNodes: (gameId) => invoke('save_nodes', { gameId }),
  fetchSave: (gameId, saveId) => invoke('fetch_save', { gameId, saveId }),
  splitAlias: async (aliasId) => withUrls(await invoke<GameEntity>('split_alias', { aliasId })),
  pendingActions: (gameId) => invoke('pending_actions', { gameId }),
  acceptActions: (gameId, ids) => invoke('accept_actions', { gameId, ids }),
  rejectActions: (gameId, ids) => invoke('reject_actions', { gameId, ids }),
  remotes: () => invoke('remotes'),
  addRemote: (extensionId, config, name) =>
    invoke('add_remote', { extensionId, config, name: name ?? null }),
  updateRemote: (remoteId, config) => invoke('update_remote', { remoteId, config }),
  renameRemote: (remoteId, name) => invoke('rename_remote', { remoteId, name }),
  setRemoteDatasets: (remoteId, datasets) => invoke('set_remote_datasets', { remoteId, datasets }),
  removeRemote: (remoteId) => invoke('remove_remote', { remoteId }),
  extensionProcesses: () => invoke('extension_processes'),
  remoteCall: (extensionId, remoteId, method, params) =>
    invoke('remote_call', { extensionId, remoteId, method, params: params ?? {} }),
  oauthProviders: () => invoke('oauth_providers'),
  remoteSchema: (extensionId) => invoke('remote_schema', { extensionId }),
  openExternalUrl: (url) => invoke('open_external_url', { url }),
};
