import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { CompatApi, CompatProbe } from '../compat-types';
import type { ProcessorApi } from '../processor-types';
import type { GameEntity } from '../types';
import type { VersionApi } from '../version-types';
import { gameWithUrls, probeOf, processorStatusOf } from '../wire-map';

const shown = (game: GameEntity): GameEntity => gameWithUrls(game, convertFileSrc);

/** The Tauri half of the probe, processor and version calls: one command per call. */
export const tauriCompat: CompatApi & ProcessorApi & VersionApi = {
  probeGame: async (gameId) => {
    const game = await invoke<GameEntity | null>('get_game', { id: gameId });
    return game && probeOf(game);
  },
  rescanGame: (gameId) =>
    invoke<CompatProbe>('probe_game_folder', { target: { gameId } }),
  probeFolder: (path) => invoke<CompatProbe>('probe_game_folder', { target: { path } }),
  suggestSavePaths: (gameId) => invoke('suggest_save_paths', { gameId }),
  processorStatus: async (gameId) => {
    const game = await invoke<GameEntity | null>('get_game', { id: gameId });
    return game && processorStatusOf(game);
  },
  processorSettings: () => invoke('processor_settings'),
  setProcessorSettings: (settings) => invoke('set_processor_settings', { settings }),
  setGameProcessor: async (gameId, config) =>
    shown(await invoke<GameEntity>('set_game_processor', { gameId, config })),
  rerunProcessor: (gameId) => invoke('rerun_processor', { gameId }),
  clearProcessorCache: async (gameId) =>
    shown(await invoke<GameEntity>('clear_processor_cache', { gameId })),
  setInstalledVersion: async (gameId, version) =>
    shown(await invoke<GameEntity>('set_installed_version', { gameId, version })),
  checkLatestVersion: (gameId) => invoke('check_latest_version', { gameId }),
  snapshotBeforeUpdate: (gameId, reason) => invoke('snapshot_before_update', { gameId, reason }),
  setDlcActive: async (gameId, dlcId, active) =>
    shown(await invoke<GameEntity>('set_dlc_active', { gameId, dlcId, active })),
  // v0.3.0 ships no updater: there is no command to call, so nothing can be updated.
  updateProvider: async () => false,
  updateGame: () =>
    Promise.reject({ code: 'version.noUpdater', message: 'No update provider is installed.' }),
};
