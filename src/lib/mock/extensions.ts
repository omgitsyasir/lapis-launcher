import type { ExtensionsOverview, InstalledExtension } from '../types';

function extension(
  id: string,
  displayName: string,
  kind: InstalledExtension['kind'],
  enabled: boolean,
  isExecutable: boolean,
  sourceKey = 'folder',
  provides = `${kind.toLowerCase()}:${id}`,
): InstalledExtension {
  return {
    id, displayName, kind, enabled, isExecutable, sourceKey,
    version: '1.0.0',
    folder: `extensions/${id}/1.0.0`,
    permissions: isExecutable ? ['network', 'gameFiles'] : [],
    provides: [provides],
    problem: null,
    installedAt: '2026-11-01T00:00:00Z',
  };
}

export function mockExtensions(): ExtensionsOverview {
  return {
    extensions: [
      extension('lapis-emu-steam', 'Steam emulator', 'Overlay', true, true, 'github:omgitsyasir/lapis-emu', 'overlay:steam-emulator'),
      extension('lapis-emu-epic', 'Epic emulator', 'Overlay', false, true, 'folder', 'overlay:epic-emulator'),
      extension('lapis-hud', 'In-game HUD', 'Companion', true, true, 'github:omgitsyasir/lapis-hud', 'companion:hud'),
      extension('lapis-meta-steam', 'Steam metadata', 'MetadataProvider', true, true, 'github:omgitsyasir/lapis-extensions-official', 'metadata:steam'),
      extension('lapis-meta-igdb', 'IGDB metadata', 'MetadataProvider', true, true, 'github:omgitsyasir/lapis-extensions-official', 'metadata:igdb'),
      extension('lapis-acq-depot', 'Depot downloader', 'Acquisition', true, true, 'github:omgitsyasir/lapis-extensions-official', 'acquisition:depot'),
      extension('lapis-presets', 'Community presets', 'Preset', true, false),
    ],
    errors: [],
  };
}
