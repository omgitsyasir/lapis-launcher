// The mock's extension registry, derived from the mock extensions the way the engine does:
// only enabled extensions without a problem, by capability prefix.

import type { CapabilityDto, RegistryDto } from '../registry-types';
import type { ExtensionsOverview, InstalledExtension } from '../types';
import { MOCK_OVERLAY_ROLES, mockEmuPrepare, type OverlayRole } from './extension-configs.ts';

type Bucket = Exclude<keyof RegistryDto, 'conflicts'>;

const BUCKETS: Record<string, Bucket> = {
  acquisition: 'acquisition',
  overlay: 'overlay',
  metadata: 'metadata',
  companion: 'companion',
  remote: 'remote',
  service: 'service',
};

const usable = (item: InstalledExtension) =>
  item.enabled && item.problem === null;

/** An overlay entry carries its pack's role (`patch` without one) and what it emulates. */
function capability(item: InstalledExtension, key: string, bucket: Bucket): CapabilityDto {
  const base: CapabilityDto = {
    extensionId: item.id,
    version: item.version,
    folder: item.folder,
    key,
    permissions: [...item.permissions],
    entryPoints: [],
  };
  if (bucket !== 'overlay') return base;
  const declared = MOCK_OVERLAY_ROLES[item.id];
  return {
    ...base,
    role: declared?.role ?? 'patch',
    ...(declared?.emulates ? { emulates: declared.emulates } : {}),
    prepare: declared?.role === 'emulator' && mockEmuPrepare(),
    prepareOptional: false,
  };
}

/** What an overlay pack is: the registry's entry while it lists one, else (a disabled pack the
 *  registry omits) the manifest stand-in, as the Rust side reads the manifest. */
export function overlayDeclaration(
  item: InstalledExtension,
  registry: RegistryDto,
): { role: OverlayRole; emulates: string | null; prepare: boolean } {
  const listed = registry.overlay.find((entry) => entry.extensionId === item.id);
  if (listed) {
    return { role: listed.role ?? 'patch', emulates: listed.emulates ?? null, prepare: listed.prepare ?? false };
  }
  const declared = MOCK_OVERLAY_ROLES[item.id];
  return {
    role: declared?.role ?? 'patch',
    emulates: declared?.emulates ?? null,
    prepare: declared?.role === 'emulator' && mockEmuPrepare(),
  };
}

export function mockRegistry(overview: ExtensionsOverview): RegistryDto {
  const reg: RegistryDto = {
    acquisition: [], overlay: [], metadata: [], companion: [], remote: [], service: [],
    conflicts: [],
  };
  for (const item of overview.extensions.filter(usable)) {
    for (const key of item.provides) {
      const bucket = BUCKETS[key.slice(0, key.indexOf(':'))];
      if (bucket) reg[bucket].push(capability(item, key, bucket));
    }
  }
  return reg;
}
