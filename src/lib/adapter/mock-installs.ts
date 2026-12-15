// The extension half of the mock engine: install, update, enable, uninstall. It keeps the
// engine's rules: nothing installed is enabled until it is asked for.

import type { ExtensionUpdate, InstallSource } from '../extension-types';
import type {
  EngineError, EngineEvent, ExtensionSource, ExtensionsOverview, InstalledExtension, LapisApi,
} from '../types';

export type MockExtensionApi = Pick<
  LapisApi,
  | 'listExtensions' | 'reloadExtensions' | 'setExtensionEnabled'
  | 'installExtension' | 'installExtensionFile' | 'installExtensionFolder'
  | 'uninstallExtension' | 'checkExtensionUpdates' | 'updateExtension'
  | 'pickExtensionZip' | 'pickExtensionFolder'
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

const slug = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');
const lastPart = (path: string) => path.split(/[/\\]/).filter(Boolean).pop() ?? 'extension';

export function createMockInstalls(
  overview: ExtensionsOverview,
  emit: (event: EngineEvent) => void,
  /** Whether a game is running, which keeps overlays and companions in use. */
  running: () => boolean = () => false,
): MockExtensionApi {
  const updated = new Set<string>();
  const changed = () => emit({ type: 'extensionsChanged' });
  const find = (id: string) =>
    overview.extensions.find((item) => item.id === id) ??
    fail('extension.notFound', 'No such extension.');

  /** Puts a new package in. A bundled id cannot be replaced from elsewhere. */
  function place(item: InstalledExtension): InstalledExtension {
    const existing = overview.extensions.find((e) => e.id === item.id);
    if (existing && (existing.source === 'bundled') !== (item.source === 'bundled')) {
      fail('extension.sourceConflict', 'That id was installed from another source.');
    }
    Object.assign(item, { enabled: existing?.enabled ?? false, problem: null });
    overview.extensions = [...overview.extensions.filter((e) => e.id !== item.id), item];
    changed();
    return structuredClone(item);
  }

  function fresh(
    id: string, displayName: string, source: ExtensionSource, sourceKey: string,
  ): InstalledExtension {
    return {
      id, displayName, source, sourceKey,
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
      const name = repo.split('/').pop() ?? repo;
      const prefix = tagPrefix?.trim().replace(/-+$/, '');
      const id = prefix || name.toLowerCase();
      return place(fresh(id, prefix || name, 'github', `github:${repo}`));
    },
    installExtensionFile: async (path) => {
      await wait();
      const name = lastPart(path).replace(/\.zip$/i, '');
      return place(fresh(slug(name) || 'extension', name, 'file', 'file'));
    },
    installExtensionFolder: async (path) => {
      await wait();
      if (path.endsWith('fail')) fail('extension.invalidManifest', 'There is no lapis-extension.json.');
      const name = lastPart(path);
      return place(fresh(slug(name) || 'extension', name, 'folder', 'folder'));
    },
    uninstallExtension: async (id) => {
      const item = find(id);
      if (item.source === 'bundled') fail('extension.bundled', 'It ships with Lapis.');
      if ((item.kind === 'Overlay' || item.kind === 'Companion') && running()) {
        fail('extension.inUse', 'A game is using it.');
      }
      overview.extensions = overview.extensions.filter((e) => e.id !== id);
      changed();
    },
    checkExtensionUpdates: async (): Promise<ExtensionUpdate[]> => {
      await wait();
      const sourced = overview.extensions.filter((item) => item.source === 'github');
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
      if (item.source !== 'github') {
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
    pickExtensionFolder: async () => 'C:\\Projects\\my-extension',
  };
}
