import { invoke } from '@tauri-apps/api/core';
import type { ConnectionApi } from '../connection-types';

/** The Tauri half of ConnectionApi: one command per call. */
export const tauriConnection: ConnectionApi = {
  p2pConnectionSettings: () => invoke('p2p_connection_settings'),
  p2pConnectionSetSettings: (settings) => invoke('p2p_connection_set_settings', { settings }),
  p2pConnectionStatus: () => invoke('p2p_connection_status'),
  p2pConnectionRestart: () => invoke('p2p_connection_restart'),
};
