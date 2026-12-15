// The mock's extension registry, derived from the mock extensions the way the engine does:
// only enabled extensions whose approval is approved or not required, by capability prefix.

import type { CapabilityDto, RegistryDto } from '../registry-types';
import type { ExtensionsOverview, InstalledExtension } from '../types';

type Bucket = Exclude<keyof RegistryDto, 'conflicts'>;

const BUCKETS: Record<string, Bucket> = {
  acquisition: 'acquisition',
  overlay: 'overlay',
  'manifest-source': 'manifestSource',
  manifestsource: 'manifestSource',
  discover: 'discover',
  'save-sync': 'saveSync',
  savesync: 'saveSync',
  preset: 'preset',
  metadata: 'metadata',
  companion: 'companion',
};

const usable = (item: InstalledExtension) =>
  item.enabled && (item.approval === 'approved' || item.approval === 'notRequired');

const capability = (item: InstalledExtension, key: string): CapabilityDto => ({
  extensionId: item.id,
  version: item.version,
  folder: item.folder,
  key,
  permissions: [...item.permissions],
  entryPoints: [],
});

export function mockRegistry(overview: ExtensionsOverview): RegistryDto {
  const reg: RegistryDto = {
    acquisition: [], overlay: [], manifestSource: [], discover: [], saveSync: [],
    preset: [], metadata: [], companion: [], conflicts: [],
  };
  for (const item of overview.extensions.filter(usable)) {
    for (const key of item.provides) {
      const bucket = BUCKETS[key.slice(0, key.indexOf(':'))];
      if (bucket) reg[bucket].push(capability(item, key));
    }
  }
  return reg;
}
