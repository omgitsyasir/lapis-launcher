import type { ExtensionsOverview, InstalledExtension } from '../types';

export const PREVIEW_KEY = 'cHJldmlldy1wdWJsaXNoZXIta2V5';

type Approval = InstalledExtension['approval'];

function extension(
  id: string,
  displayName: string,
  kind: InstalledExtension['kind'],
  enabled: boolean,
  isExecutable: boolean,
  approval: Approval,
  sourceKey = 'folder',
  provides = `${kind.toLowerCase()}:${id}`,
): InstalledExtension {
  return {
    id, displayName, kind, enabled, isExecutable, approval, sourceKey,
    version: '1.0.0',
    folder: `extensions/${id}/1.0.0`,
    publisherKey: isExecutable ? PREVIEW_KEY : null,
    permissions: isExecutable ? ['network', 'gameFiles'] : [],
    provides: [provides],
    problem:
      approval === 'needed' ? 'this version has not been approved'
      : approval === 'changed' ? 'this is not the build that was approved'
      : null,
    installedAt: '2026-11-01T00:00:00Z',
  };
}

export function mockExtensions(): ExtensionsOverview {
  return {
    extensions: [
      extension('lapis-emu-steam', 'Steam emulator', 'Overlay', true, true, 'approved', 'github:omgitsyasir/lapis-emu', 'overlay:steam-emulator'),
      extension('lapis-emu-epic', 'Epic emulator', 'Overlay', false, true, 'needed', 'folder', 'overlay:epic-emulator'),
      extension('lapis-hud', 'In-game HUD', 'Companion', true, true, 'approved', 'github:omgitsyasir/lapis-hud', 'companion:hud'),
      extension('lapis-meta-steam', 'Steam metadata', 'MetadataProvider', true, true, 'approved', 'github:omgitsyasir/lapis-extensions-official', 'metadata:steam'),
      extension('lapis-meta-igdb', 'IGDB metadata', 'MetadataProvider', true, true, 'approved', 'github:omgitsyasir/lapis-extensions-official', 'metadata:igdb'),
      extension('lapis-acq-depot', 'Depot downloader', 'Acquisition', true, true, 'approved', 'github:omgitsyasir/lapis-extensions-official', 'acquisition:depot'),
      extension('lapis-presets', 'Community presets', 'Preset', true, false, 'notRequired'),
    ],
    errors: [],
    publishers: [
      { key: PREVIEW_KEY, name: 'Preview Publisher', addedAt: '2026-11-01T00:00:00Z' },
    ],
  };
}
