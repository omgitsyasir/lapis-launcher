import type { ExtensionSource, ExtensionsOverview, InstalledExtension } from '../types';

function extension(
  id: string,
  displayName: string,
  kind: InstalledExtension['kind'],
  enabled: boolean,
  source: ExtensionSource,
  provides: string,
  sourceKey = source === 'github' ? 'github:omgitsyasir/lapis-extensions-official' : source,
): InstalledExtension {
  return {
    id, displayName, kind, enabled, source, sourceKey,
    isExecutable: true,
    version: '1.0.0',
    folder: `extensions/${id}/1.0.0`,
    permissions: ['network', 'gameFiles'],
    provides: [provides],
    problem: null,
    installedAt: '2026-11-01T00:00:00Z',
  };
}

/** Five bundled ones (lapis-p2p is added by `withMockP2p`) and three the person added. */
export function mockExtensions(): ExtensionsOverview {
  return {
    extensions: [
      extension('lapis-emu-steam', 'Steam emulator', 'Overlay', true, 'bundled', 'overlay:steam-emulator'),
      extension('lapis-hud', 'In-game HUD', 'Companion', true, 'bundled', 'companion:hud'),
      extension('lapis-meta-steam', 'Steam metadata', 'MetadataProvider', true, 'bundled', 'metadata:steam'),
      extension('lapis-discord', 'Discord presence', 'Service', true, 'bundled', 'service:discord'),
      extension('lapis-emu-epic', 'Epic emulator', 'Overlay', false, 'folder', 'overlay:epic-emulator'),
      extension('lapis-meta-igdb', 'IGDB metadata', 'MetadataProvider', true, 'github', 'metadata:igdb'),
      extension('lapis-acq-depot', 'Depot downloader', 'Acquisition', true, 'github', 'acquisition:depot'),
      extension('lapis-remote-store', 'Cloud remote store', 'Remote', true, 'bundled', 'remote:store'),
    ],
    errors: [],
  };
}
