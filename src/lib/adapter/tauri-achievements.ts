import { invoke } from '@tauri-apps/api/core';
import type { AchievementSourcesApi } from '../achievement-types';
import type { GameEntity } from '../types';
import { withUrls } from './tauri-urls';

/** The Tauri half of the achievement source calls: one command per call. */
export const tauriAchievements: AchievementSourcesApi = {
  setAchievementSources: async (gameId, rules) =>
    withUrls(await invoke<GameEntity>('set_achievement_sources', { gameId, rules })),
  achievementFormats: () => invoke('achievement_formats'),
  testAchievementSource: (gameId, rule) => invoke('test_achievement_source', { gameId, rule }),
};
