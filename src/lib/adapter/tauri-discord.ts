// Per-game extension settings (Edit Game > Discord): one command per call.

import { invoke } from '@tauri-apps/api/core';
import type { GameExtensionSettingsApi } from '../extension-types';
import type { DiscordStatusApi } from '../discord-types';

export const tauriDiscord: GameExtensionSettingsApi & DiscordStatusApi = {
  discordStatus: () => invoke('discord_status'),
  gameExtensionSettings: (gameId, extensionId) => invoke('game_extension_settings', { gameId, extensionId }),
  setGameExtensionSettings: (gameId, extensionId, values) =>
    invoke('set_game_extension_settings', { gameId, extensionId, values }),
  effectiveGameExtensionSettings: (gameId, extensionId) =>
    invoke('effective_game_extension_settings', { gameId, extensionId }),
};
