import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { open } from '@tauri-apps/plugin-dialog';
import type { P2pApi, P2pEvent } from '../p2p-types';

/** The Tauri half of P2pApi: one command per call, one event stream. */
export const tauriP2p: P2pApi = {
  p2pStatus: () => invoke('p2p_status'),
  p2pRetry: () => invoke('p2p_retry'),
  p2pSetEnabled: (enabled) => invoke('p2p_set_enabled', { enabled }),
  p2pSetDeviceName: (name) => invoke('p2p_set_device_name', { name }),
  p2pForgetDevice: () => invoke('p2p_forget_device'),
  p2pPairStart: (mode) => invoke('p2p_pair_start', { mode }),
  p2pPairAccept: (codeOrUri, name) => invoke('p2p_pair_accept', { codeOrUri, name }),
  p2pPairCancel: (sessionId) => invoke('p2p_pair_cancel', { sessionId }),
  p2pFriends: () => invoke('p2p_friends'),
  p2pRenameFriend: (deviceId, name) => invoke('p2p_rename_friend', { deviceId, name }),
  p2pRemoveFriend: (deviceId) => invoke('p2p_remove_friend', { deviceId }),
  p2pDevicePairStart: (mode) => invoke('p2p_device_pair_start', { mode }),
  p2pDevicePairAccept: (codeOrUri, name) => invoke('p2p_device_pair_accept', { codeOrUri, name }),
  p2pDevicePairCancel: (sessionId) => invoke('p2p_device_pair_cancel', { sessionId }),
  p2pDeviceFinishLinking: (deviceId) => invoke('p2p_device_finish_linking', { deviceId }),
  p2pDevices: () => invoke('p2p_devices'),
  p2pDeviceUnlink: (deviceId) => invoke('p2p_device_unlink', { deviceId }),
  p2pDeviceRemove: (deviceId, engineDeviceId) =>
    invoke('p2p_device_remove', { deviceId, engineDeviceId }),
  p2pDeviceMembers: () => invoke('p2p_device_members'),
  p2pDeviceSyncRepair: () => invoke('p2p_device_sync_repair'),
  p2pOfferGame: (gameId, friendIds) => invoke('p2p_offer_game', { gameId, friendIds }),
  p2pOfferExtension: (extensionId, friendIds) =>
    invoke('p2p_offer_extension', { extensionId, friendIds }),
  p2pWithdraw: (share, friendId) => invoke('p2p_withdraw', { share, friendId }),
  p2pOutgoing: () => invoke('p2p_outgoing'),
  p2pIncoming: () => invoke('p2p_incoming'),
  p2pAccept: (offerId) => invoke('p2p_accept', { offerId }),
  p2pDecline: (offerId) => invoke('p2p_decline', { offerId }),
  p2pInstallGame: (offerId, destination) => invoke('p2p_install_game', { offerId, destination }),
  p2pInstallExtension: (offerId) => invoke('p2p_install_extension', { offerId }),
  pickLibraryFolder: async () => {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === 'string' ? picked : null;
  },
  subscribeP2p: (handler) => listen<P2pEvent>('p2p-event', (event) => handler(event.payload)),
};
