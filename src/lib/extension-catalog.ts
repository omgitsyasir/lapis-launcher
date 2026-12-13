import type { CatalogEntry } from './extension-types';

const OFFICIAL = 'Lapis Official';

/** The official extensions. Nothing here is trusted: the publisher key arrives with the download. */
export const OFFICIAL_CATALOG: CatalogEntry[] = [
  {
    id: 'lapis-meta-steam',
    displayName: 'Steam metadata',
    description: 'Fills in covers, descriptions and details from Steam.',
    repo: 'omgitsyasir/lapis-extensions-official',
    tagPrefix: 'lapis-meta-steam-',
    publisherName: OFFICIAL,
  },
  {
    id: 'lapis-p2p',
    displayName: 'Peer-to-peer transfers',
    description: 'Lets games be shared between your own devices.',
    repo: 'omgitsyasir/lapis-extensions-official',
    tagPrefix: 'lapis-p2p-',
    publisherName: OFFICIAL,
  },
  {
    id: 'lapis-emu-steam',
    displayName: 'Steam emulator',
    description: 'Runs Steam games through a filesystem overlay.',
    repo: 'omgitsyasir/lapis-emu',
    publisherName: OFFICIAL,
  },
  {
    id: 'lapis-hud',
    displayName: 'In-game HUD',
    description: 'An in-game overlay that talks to Lapis.',
    repo: 'omgitsyasir/lapis-hud',
    publisherName: OFFICIAL,
  },
];
