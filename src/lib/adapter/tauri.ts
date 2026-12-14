import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { RefreshResult } from '../edit-types';
import { mapAssets, trailerFromWire, type GameDetails, type WireTrailer } from '../media-types';
import { open } from '@tauri-apps/plugin-dialog';
import { tauriP2p } from './tauri-p2p';
import type { ArtworkImage, EngineEvent, GameEntity, LapisApi } from '../types';
import type { EffectiveDetails } from '../user-types';

const assetUrl = (path: string): string => convertFileSrc(path);

/** The engine hands over absolute files (Rust resolves them); the window needs URLs. */
function withUrls(game: GameEntity): GameEntity {
  const image = (item: ArtworkImage): ArtworkImage =>
    item.localPath ? { ...item, remoteUrl: assetUrl(item.localPath) } : item;
  const effective = game.effective && {
    ...game.effective,
    icon: game.effective.icon && image(game.effective.icon),
    cover: game.effective.cover && image(game.effective.cover),
    background: game.effective.background && image(game.effective.background),
  } satisfies EffectiveDetails;
  const urls = { ...game, artwork: { ...game.artwork, images: game.artwork.images.map(image) } };
  return effective ? { ...urls, effective } : urls;
}

export const tauriApi: LapisApi = {
  ...tauriP2p,
  status: () => invoke('get_engine_status'),
  listGames: async () => (await invoke<GameEntity[]>('list_games')).map(withUrls),
  getGame: async (id) => {
    const game = await invoke<GameEntity | null>('get_game', { id });
    return game && withUrls(game);
  },
  gameDetails: async (canonicalId) => {
    const found = await invoke<(Omit<GameDetails, 'trailers'> & { trailers: WireTrailer[] }) | null>(
      'game_details',
      { canonicalId },
    );
    return found && mapAssets({ ...found, trailers: found.trailers.map(trailerFromWire) }, assetUrl);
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
  listExtensions: () => invoke('list_extensions'),
  reloadExtensions: () => invoke('reload_extensions'),
  setExtensionEnabled: (id, enabled) => invoke('set_extension_enabled', { id, enabled }),
  approveExtension: (id, version) => invoke('approve_extension', { id, version }),
  revokeExtensionApproval: (id, version) => invoke('revoke_extension_approval', { id, version }),
  trustPublisher: (key, name) => invoke('trust_publisher', { key, name }),
  untrustPublisher: (key) => invoke('untrust_publisher', { key }),
  installExtension: (source) => invoke('install_extension', { source }),
  installExtensionFile: (path) => invoke('install_extension_file', { path }),
  checkExtensionUpdates: () => invoke('check_extension_updates'),
  updateExtension: (id) => invoke('update_extension', { id }),
  publisherFingerprint: (key) => invoke('publisher_fingerprint', { key }),
  pickExtensionZip: async () => {
    const picked = await open({
      multiple: false,
      directory: false,
      filters: [{ name: 'Lapis extension', extensions: ['zip'] }],
    });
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
  steamKeyStatus: () => invoke('steam_key_status'),
  setSteamKey: (key) => invoke('set_steam_key', { key }),
  getIdentity: () => invoke('get_identity'),
  setIdentity: (identity) => invoke('set_identity', { identity }),
  regenerateSteamId: () => invoke('regenerate_steam_id'),
  emulatorStatus: (gameId) => invoke('emulator_status', { gameId }),
  bindEmulator: (gameId, extensionId, appId, confirmed) =>
    invoke('bind_emulator', { gameId, extensionId, appId, confirmed }),
  clearEmulator: (gameId) => invoke('clear_emulator', { gameId }),
  playInfo: (gameId) => invoke('play_info', { gameId }),
  suspendGame: (gameId) => invoke('suspend_game', { gameId }),
  resumeGame: (gameId) => invoke('resume_game', { gameId }),
  uninstallPlan: (gameId, choice) => invoke('uninstall_plan', { gameId, choice }),
  uninstallGame: (gameId, choice) => invoke('uninstall_game', { gameId, choice }),
  appInfo: () => invoke('app_info'),
  checkUpdate: () => invoke('check_update'),
  installUpdate: (version) => invoke('install_update', { version }),
  searchGames: (query, limit) => invoke('search_games', { query, limit }),
  discoverTags: () => invoke('discover_tags'),
  listByTag: (tagId, limit) => invoke('list_by_tag', { tagId, limit }),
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
  probeGame: async () => null,
  processorStatus: async () => null,
  playtimeDays: async () => null,
  subscribe: (handler) => listen<EngineEvent>('engine-event', (event) => handler(event.payload)),
};
