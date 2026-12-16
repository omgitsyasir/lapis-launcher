import { invoke } from '@tauri-apps/api/core';
import type { ConfigPathsApi } from '../config-path-types';
import type { GameEntity } from '../types';
import { withUrls } from './tauri-urls';

/** The Tauri half of the config path calls: one command per call. */
export const tauriConfigPaths: ConfigPathsApi = {
  setConfigPaths: async (gameId, rules) =>
    withUrls(await invoke<GameEntity>('set_config_paths', { gameId, rules })),
  testConfigPath: (gameId, rule) => invoke('test_config_path', { gameId, rule }),
};
