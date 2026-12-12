import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { EngineEvent, LapisApi } from '../types';

export const tauriApi: LapisApi = {
  status: () => invoke('get_engine_status'),
  listGames: () => invoke('list_games'),
  getGame: (id) => invoke('get_game', { id }),
  launchGame: (request) => invoke('launch_game', { request }),
  stopGame: (gameId) => invoke('stop_game', { gameId }),
  listTransfers: (limit) => invoke('list_transfers', { limit }),
  pauseTransfer: (id) => invoke('pause_transfer', { id }),
  resumeTransfer: (id) => invoke('resume_transfer', { id }),
  cancelTransfer: (id) => invoke('cancel_transfer', { id }),
  discardTransfer: (id) => invoke('discard_transfer', { id }),
  snapshotSaves: (request) => invoke('snapshot_saves', { request }),
  restoreSaves: (request, saveId) => invoke('restore_saves', { request, saveId }),
  saveHistory: (gameId, limit) => invoke('save_history', { gameId, limit }),
  listSaves: (limitPerGame) => invoke('list_saves', { limitPerGame }),
  listExtensions: () => invoke('list_extensions'),
  reloadExtensions: () => invoke('reload_extensions'),
  setExtensionEnabled: (id, enabled) => invoke('set_extension_enabled', { id, enabled }),
  approveExtension: (id, version) => invoke('approve_extension', { id, version }),
  revokeExtensionApproval: (id, version) => invoke('revoke_extension_approval', { id, version }),
  trustPublisher: (key, name) => invoke('trust_publisher', { key, name }),
  untrustPublisher: (key) => invoke('untrust_publisher', { key }),
  playtimeDays: async () => null,
  subscribe: (handler) => listen<EngineEvent>('engine-event', (event) => handler(event.payload)),
};
