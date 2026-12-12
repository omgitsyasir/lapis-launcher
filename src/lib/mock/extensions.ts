import type { ExtensionsOverview, InstalledExtension } from '../types';

function extension(
  id: string,
  displayName: string,
  kind: InstalledExtension['kind'],
  enabled: boolean,
  isExecutable: boolean,
): InstalledExtension {
  return {
    id, displayName, kind, enabled, isExecutable,
    version: '1.0.0',
    folder: `extensions/${id}/1.0.0`,
    publisherKey: isExecutable ? 'cHJldmlldy1wdWJsaXNoZXIta2V5' : null,
    permissions: isExecutable ? ['network', 'gameFiles'] : [],
  };
}

export function mockExtensions(): ExtensionsOverview {
  return {
    extensions: [
      extension('lapis-emu-steam', 'Steam emulator', 'Overlay', true, true),
      extension('lapis-emu-epic', 'Epic emulator', 'Overlay', false, true),
      extension('lapis-presets', 'Community presets', 'Preset', true, false),
    ],
    errors: [
      { folder: 'extensions/lapis-emu-epic/1.0.0', extensionId: 'lapis-emu-epic', message: 'this version has not been approved' },
    ],
    publishers: [
      { key: 'cHJldmlldy1wdWJsaXNoZXIta2V5', name: 'Preview Publisher', addedAt: '2026-11-01T00:00:00Z' },
    ],
  };
}
