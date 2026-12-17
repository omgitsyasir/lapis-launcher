import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { RefreshResult } from '../edit-types';
import { mapAssets, type GameDetails } from '../media-types';
import { open } from '@tauri-apps/plugin-dialog';
import { tauriAchievements } from './tauri-achievements';
import { tauriCompat } from './tauri-compat';
import { tauriConfigPaths } from './tauri-config-paths';
import { tauriConnection } from './tauri-connection';
import { tauriDiscord } from './tauri-discord';
import { tauriFriends } from './tauri-friends';
import { tauriP2p } from './tauri-p2p';
import { tauriProfile } from './tauri-profile';
import { tauriStorage } from './tauri-storage';
import { tauriSync } from './tauri-sync';
import { tauriUserIdentity } from './tauri-user-identity';
import type { EngineEvent, GameEntity, LapisApi } from '../types';
import { playtimeByDay, playtimeWindow, type PlaytimeDayWire } from '../playtime-map';
import { assetUrl, withUrls } from './tauri-urls';

export const tauriApi: LapisApi = {
  ...tauriP2p,
  ...tauriConnection,
  ...tauriSync,
  ...tauriCompat,
  ...tauriAchievements,
  ...tauriConfigPaths,
  ...tauriDiscord,
  ...tauriStorage,
  ...tauriUserIdentity,
  ...tauriProfile,
  ...tauriFriends,
  hostSettings: () => invoke('host_settings'),
  setHostSettings: (changes) => invoke('set_host_settings', { changes }),
  runAttributes: (gameId) => invoke('run_attributes', { gameId }),
  setRunAttributes: (gameId, changes) => invoke('set_run_attributes', { gameId, changes }),
  status: () => invoke('get_engine_status'),
  listGames: async () => (await invoke<GameEntity[]>('list_games')).map(withUrls),
  getGame: async (id) => {
    const game = await invoke<GameEntity | null>('get_game', { id });
    return game && withUrls(game);
  },
  gameDetails: async (canonicalId) => {
    const found = await invoke<GameDetails | null>('game_details', { canonicalId });
    return found && mapAssets(found, assetUrl);
  },
  assetUrl,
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
  listRegistry: () => invoke('extension_registry'),
  enqueueTransfer: (request) => invoke('enqueue_transfer', { request }),
  listExtensions: () => invoke('list_extensions'),
  reloadExtensions: () => invoke('reload_extensions'),
  setExtensionEnabled: (id, enabled) => invoke('set_extension_enabled', { id, enabled }),
  installExtension: (source) => invoke('install_extension', { source }),
  installExtensionFile: (path) => invoke('install_extension_file', { path }),
  installExtensionFolder: (path) => invoke('install_extension_folder', { path }),
  uninstallExtension: (id) => invoke('uninstall_extension', { id }),
  checkExtensionUpdates: () => invoke('check_extension_updates'),
  updateExtension: (id) => invoke('update_extension', { id }),
  pickExtensionZip: async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Lapis extension', extensions: ['zip'] }],
    });
    return typeof picked === 'string' ? picked : null;
  },
  pickExtensionFolder: async () => {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === 'string' ? picked : null;
  },
  pickFolder: async () => {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === 'string' ? picked : null;
  },
  addLocalGame: async (input) => withUrls(await invoke<GameEntity>('add_local_game', { input })),
  setGameActions: async (gameId, actions) =>
    withUrls(await invoke<GameEntity>('set_game_actions', { gameId, actions })),
  setGameSavePaths: async (gameId, rules) =>
    withUrls(await invoke<GameEntity>('set_game_save_paths', { gameId, rules })),
  refreshMetadata: async (gameId, replace) => {
    const result = await invoke<RefreshResult>('refresh_metadata', { gameId, replace });
    return { ...result, game: withUrls(result.game) };
  },
  cancelMetadataRefresh: (gameId) => invoke('cancel_metadata_refresh', { gameId }),
  extensionConfig: (id) => invoke('extension_config', { id }),
  setExtensionConfig: (id, value) => invoke('set_extension_config', { id, value }),
  getIdentity: () => invoke('get_identity'),
  setIdentity: (identity) => invoke('set_identity', { identity }),
  regenerateSteamId: () => invoke('regenerate_steam_id'),
  emulatorStatus: (gameId) => invoke('emulator_status', { gameId }),
  bindEmulator: (gameId, extensionId, appId, confirmed, relink) =>
    invoke('bind_emulator', { gameId, extensionId, appId, confirmed, relink }),
  clearEmulator: (gameId) => invoke('clear_emulator', { gameId }),
  playInfo: (gameId) => invoke('play_info', { gameId }),
  suspendGame: (gameId) => invoke('suspend_game', { gameId }),
  resumeGame: (gameId) => invoke('resume_game', { gameId }),
  uninstallPlan: (gameId, choice) => invoke('uninstall_plan', { gameId, choice }),
  uninstallGame: (gameId, choice) => invoke('uninstall_game', { gameId, choice }),
  appInfo: () => invoke('app_info'),
  checkUpdate: () => invoke('check_update'),
  installUpdate: (version) => invoke('install_update', { version }),
  searchGames: (query, limit, provider) =>
    invoke('search_games', { query, limit, provider: provider ?? null }),
  discoverTags: (provider) => invoke('discover_tags', { provider: provider ?? null }),
  listByTag: (tagId, limit, provider) =>
    invoke('list_by_tag', { tagId, limit, provider: provider ?? null }),
  addCatalogGame: async (canonicalId, title) =>
    withUrls(await invoke<GameEntity>('add_catalog_game', { canonicalId, title })),
  setUserDetails: async (gameId, input) =>
    withUrls(await invoke<GameEntity>('set_user_details', { gameId, input })),
  setTitle: async (gameId, title) => withUrls(await invoke<GameEntity>('set_title', { gameId, title })),
  openMediaFolder: (gameId) => invoke('open_media_folder', { gameId }),
  relinkGame: async (gameId, canonicalId) =>
    withUrls(await invoke<GameEntity>('relink_game', { gameId, canonicalId })),
  setInstallDir: async (gameId, path) =>
    withUrls(await invoke<GameEntity>('set_install_dir', { gameId, path })),
  recalculateInstallSize: (gameId) => invoke('recalculate_install_size', { gameId }),
  emulatorSaveDir: (gameId) => invoke('emulator_save_dir', { gameId }),
  openEmulatorSaveDir: (gameId) => invoke('open_emulator_save_dir', { gameId }),
  emulatorSavesMode: () => invoke('emulator_saves_mode'),
  setEmulatorSavesMode: (mode) => invoke('set_emulator_saves_mode', { mode }),
  pickExecutable: async (installDir) => {
    const picked = await open({
      multiple: false,
      directory: false,
      defaultPath: installDir ?? undefined,
      filters: [
        { name: 'Programs', extensions: ['exe', 'bat', 'cmd', 'sh', 'x86_64', 'AppImage'] },
        { name: 'All files', extensions: ['*'] },
      ],
    });
    return typeof picked === 'string' ? picked : null;
  },
  scriptsSettings: () => invoke('scripts_settings'),
  setScriptsSettings: (settings) => invoke('set_scripts_settings', { settings }),
  setGameScripts: async (gameId, scripts) =>
    withUrls(await invoke<GameEntity>('set_game_scripts', { gameId, scripts })),
  testScript: (gameId, hook, script) => invoke('test_script', { gameId, hook, script }),
  pickImageFile: async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Images', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif', 'ico'] }],
    });
    return typeof picked === 'string' ? picked : null;
  },
  playtimeDays: async (deviceId) => {
    const { dates, ...window } = playtimeWindow(new Date());
    const wire = await invoke<PlaytimeDayWire[]>('playtime_days', { ...window, deviceId: deviceId ?? null });
    return playtimeByDay(wire, dates);
  },
  subscribe: (handler) => listen<EngineEvent>('engine-event', (event) => handler(event.payload)),
};
