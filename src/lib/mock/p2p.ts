import type { Friend, IncomingOffer } from '../p2p-types';
import type { ExtensionsOverview, InstalledExtension } from '../types';
import { PREVIEW_KEY } from './extensions';

export const MOCK_DEVICE_ID = 'MOCK-DEVICE-AAAA';
export const MOCK_DEVICE_NAME = 'This PC';
export const MOCK_PAIR_CODE = 'K7Q2-9XPM';
export const MOCK_INVITE = 'lapis://pair?v=1&id=mock';

/** The lapis-p2p extension, installed and approved but off, as the preview starts. */
function p2pExtension(): InstalledExtension {
  return {
    id: 'lapis-p2p',
    displayName: 'Peer-to-peer transfers',
    version: '0.1.0',
    kind: 'Acquisition',
    enabled: false,
    isExecutable: true,
    approval: 'approved',
    problem: null,
    sourceKey: 'github:omgitsyasir/lapis-extensions-official',
    folder: 'extensions/lapis-p2p/0.1.0',
    publisherKey: PREVIEW_KEY,
    permissions: ['network', 'gameFiles'],
    provides: ['acquisition:p2p'],
    installedAt: '2026-11-01T00:00:00Z',
  };
}

export function withMockP2p(overview: ExtensionsOverview): ExtensionsOverview {
  return { ...overview, extensions: [...overview.extensions, p2pExtension()] };
}

export function mockFriends(): Friend[] {
  return [
    {
      deviceId: 'MOCK-FRIEND-AAAA',
      name: 'Sam’s laptop',
      role: 'restricted',
      state: 'connected-lan',
      transport: 'lan',
      rttMillis: 4,
    },
  ];
}

export function mockIncoming(): IncomingOffer[] {
  const from = { deviceId: 'MOCK-FRIEND-AAAA', name: 'Sam’s laptop' };
  const receivedAt = new Date().toISOString();
  return [
    {
      offerId: 'offer-game-1',
      from,
      kind: 'game',
      state: 'pending',
      receivedAt,
      summary: {
        title: 'Hollow Lantern',
        canonicalId: 'local:hollow-lantern',
        sizeBytes: 6_400_000_000,
        fileCount: 1840,
      },
      error: null,
    },
    {
      offerId: 'offer-ext-1',
      from,
      kind: 'extension',
      state: 'pending',
      receivedAt,
      summary: {
        id: 'lapis-theme-pack',
        version: '1.2.0',
        displayName: 'Theme pack',
        publisherKey: 'bW9jay1mcmllbmQtcHVibGlzaGVyLWtleQ==',
      },
      error: null,
    },
  ];
}
