// Per-game extension settings (Edit Game > Discord) and the Discord preview's data: one command per call.

import { invoke } from '@tauri-apps/api/core';
import type { GameExtensionSettingsApi } from '../extension-types';
import type { DiscordPresenceApi, DiscordStatusApi } from '../discord-types';

export const tauriDiscord: GameExtensionSettingsApi & DiscordStatusApi & DiscordPresenceApi = {
  discordStatus: () => invoke('discord_status'),
  presenceText: (gameId, language) => invoke('presence_text', { gameId, language }),
  gameExtensionSettings: (gameId, extensionId) => invoke('game_extension_settings', { gameId, extensionId }),
  setGameExtensionSettings: (gameId, extensionId, values) =>
    invoke('set_game_extension_settings', { gameId, extensionId, values }),
  effectiveGameExtensionSettings: (gameId, extensionId) =>
    invoke('effective_game_extension_settings', { gameId, extensionId }),
};
