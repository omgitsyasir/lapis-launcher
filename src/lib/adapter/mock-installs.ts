// The extension half of the mock engine: install, update, enable. It keeps the
// engine's rules: nothing installed is enabled until it is asked for.

import { OFFICIAL_CATALOG } from '../extension-catalog';
import type { ExtensionUpdate, InstallSource } from '../extension-types';
import type {
  EngineError, EngineEvent, ExtensionsOverview, InstalledExtension, LapisApi,
} from '../types';

export type MockExtensionApi = Pick<
  LapisApi,
  | 'listExtensions' | 'reloadExtensions' | 'setExtensionEnabled'
  | 'installExtension'
  | 'installExtensionFile' | 'checkExtensionUpdates' | 'updateExtension'
  | 'pickExtensionZip'
>;

const NETWORK_MS = 800;

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};
const wait = () => new Promise((done) => setTimeout(done, NETWORK_MS));

function bump(version: string): string {
  const [major = '1', minor = '0'] = version.split('.');
  return `${major}.${Number(minor) + 1}.0`;
}

export function createMockInstalls(
  overview: ExtensionsOverview,
  emit: (event: EngineEvent) => void,
): MockExtensionApi {
  const updated = new Set<string>();
  let files = 0;
  const changed = () => emit({ type: 'extensionsChanged' });
  const find = (id: string) =>
    overview.extensions.find((item) => item.id === id) ??
    fail('extension.notFound', 'No such extension.');

  function place(item: InstalledExtension): InstalledExtension {
    Object.assign(item, { enabled: false, problem: null });
    overview.extensions = [...overview.extensions.filter((e) => e.id !== item.id), item];
    changed();
    return structuredClone(item);
  }

  function fresh(id: string, displayName: string, sourceKey: string): InstalledExtension {
    return {
      id, displayName, sourceKey,
      version: '1.0.0',
      kind: 'Acquisition',
      enabled: false,
      isExecutable: true,
      folder: `extensions/${id}/1.0.0`,
      permissions: ['network'],
      provides: [`acquisition:${id}`],
      problem: null,
      installedAt: new Date().toISOString(),
    };
  }

  return {
    listExtensions: async () => structuredClone(overview),
    reloadExtensions: async () => void changed(),
    setExtensionEnabled: async (id, enabled) => {
      const item = find(id);
      if (enabled && item.problem !== null) fail('extension.notUsable', item.problem);
      item.enabled = enabled;
      changed();
    },
    installExtension: async ({ repo, tagPrefix }: InstallSource) => {
      await wait();
      if (repo.startsWith('fail/')) fail('extension.releaseNotFound', 'No such release.');
      if (repo.startsWith('limit/')) fail('extension.rateLimited', 'Too many requests.');
      const entry = OFFICIAL_CATALOG.find(
        (item) => item.repo === repo && (item.tagPrefix ?? '') === (tagPrefix?.trim() ?? ''),
      );
      const name = repo.split('/').pop() ?? repo;
      const id = entry?.id ?? name.toLowerCase();
      const sourceKey = `github:${repo}`;
      const existing = overview.extensions.find((item) => item.id === id);
      if (existing && existing.sourceKey !== sourceKey) {
        fail('extension.sourceConflict', 'That id was installed from another source.');
      }
      return place(fresh(id, entry?.displayName ?? name, sourceKey));
    },
    installExtensionFile: async (path) => {
      await wait();
      const name = (path.split(/[/\\]/).pop() ?? 'extension').replace(/\.zip$/i, '');
      files += 1;
      const id = `file-${files}-${name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`;
      return place(fresh(id, name, 'folder'));
    },
    checkExtensionUpdates: async (): Promise<ExtensionUpdate[]> => {
      await wait();
      const sourced = overview.extensions.filter((item) => item.sourceKey.startsWith('github:'));
      return sourced.map((item, index) => {
        const available = index === 0 && !updated.has(item.id);
        return {
          extensionId: item.id,
          installedVersion: item.version,
          installedTag: `v${item.version}`,
          latestTag: `v${available ? bump(item.version) : item.version}`,
          available,
          error: null,
        };
      });
    },
    updateExtension: async (id) => {
      await wait();
      const item = find(id);
      if (!item.sourceKey.startsWith('github:')) {
        fail('extension.notFromRelease', 'It was not installed from a release.');
      }
      if (updated.has(id)) return null;
      updated.add(id);
      // Like the engine, an update keeps `enabled`.
      item.version = bump(item.version);
      changed();
      return structuredClone(item);
    },
    pickExtensionZip: async () => 'C:\\Downloads\\lapis-extension-windows.zip',
  };
}
