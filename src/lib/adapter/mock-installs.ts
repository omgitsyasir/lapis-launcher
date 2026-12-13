// The extension half of the mock engine: install, update, trust, approve, enable. It keeps the
// engine's rules: nothing installed is trusted, approved or enabled until each is asked for.

import { OFFICIAL_CATALOG } from '../extension-catalog';
import type { ExtensionUpdate, InstallSource } from '../extension-types';
import type {
  EngineError, EngineEvent, ExtensionsOverview, InstalledExtension, LapisApi,
} from '../types';

export type MockExtensionApi = Pick<
  LapisApi,
  | 'listExtensions' | 'reloadExtensions' | 'setExtensionEnabled' | 'approveExtension'
  | 'revokeExtensionApproval' | 'trustPublisher' | 'untrustPublisher' | 'installExtension'
  | 'installExtensionFile' | 'checkExtensionUpdates' | 'updateExtension'
  | 'publisherFingerprint' | 'pickExtensionZip'
>;

const NETWORK_MS = 800;
const OFFICIAL_KEY = 'T2ZmaWNpYWwtbGFwaXMtcHVibGlzaGVyLWtleQ==';
const UNTRUSTED = 'its publisher is not trusted';
const CHANGED = 'this is not the build that was approved';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};
const wait = () => new Promise((done) => setTimeout(done, NETWORK_MS));
const isKey = (key: string) => /^[A-Za-z0-9+/]+=*$/.test(key);

/** A stable made-up key for a source the preview has never seen. */
function keyFor(seed: string): string {
  let hash = 7;
  for (const char of seed) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
  return btoa(`preview-key-${hash.toString(16)}`);
}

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
  const trusted = (key: string | null) => overview.publishers.some((item) => item.key === key);

  function place(item: InstalledExtension): InstalledExtension {
    const ok = trusted(item.publisherKey);
    Object.assign(item, {
      enabled: false,
      approval: ok ? 'needed' : 'refused',
      problem: ok ? 'this version has not been approved' : UNTRUSTED,
    });
    overview.extensions = [...overview.extensions.filter((e) => e.id !== item.id), item];
    changed();
    return structuredClone(item);
  }

  function fresh(id: string, displayName: string, key: string, sourceKey: string): InstalledExtension {
    return {
      id, displayName, sourceKey,
      version: '1.0.0',
      kind: 'Acquisition',
      enabled: false,
      isExecutable: true,
      folder: `extensions/${id}/1.0.0`,
      publisherKey: key,
      permissions: ['network'],
      provides: [`acquisition:${id}`],
      approval: 'refused',
      problem: null,
      installedAt: new Date().toISOString(),
    };
  }

  return {
    listExtensions: async () => structuredClone(overview),
    reloadExtensions: async () => void changed(),
    setExtensionEnabled: async (id, enabled) => {
      const item = find(id);
      if (enabled && item.approval !== 'approved' && item.approval !== 'notRequired') {
        fail('extension.notUsable', item.problem ?? 'Approve this version before enabling it.');
      }
      item.enabled = enabled;
      changed();
    },
    approveExtension: async (id) => {
      const item = find(id);
      if (item.approval === 'refused') fail('extension.notUsable', item.problem ?? UNTRUSTED);
      Object.assign(item, { approval: 'approved', problem: null });
      changed();
    },
    revokeExtensionApproval: async (id) => {
      // Like the engine, this leaves `enabled` alone.
      const item = find(id);
      if (item.approval === 'approved') Object.assign(item, { approval: 'needed', problem: 'this version has not been approved' });
      changed();
    },
    trustPublisher: async (key, name) => {
      if (!isKey(key)) fail('extension.invalidPublisherKey', 'That is not a base64 key.');
      const others = overview.publishers.filter((item) => item.key !== key);
      overview.publishers = [...others, { key, name, addedAt: new Date().toISOString() }];
      for (const item of overview.extensions) {
        if (item.publisherKey === key && item.approval === 'refused') {
          Object.assign(item, { approval: 'needed', problem: 'this version has not been approved' });
        }
      }
      changed();
    },
    untrustPublisher: async (key) => {
      overview.publishers = overview.publishers.filter((item) => item.key !== key);
      for (const item of overview.extensions) {
        if (item.publisherKey === key && item.isExecutable) {
          Object.assign(item, { approval: 'refused', problem: UNTRUSTED, enabled: false });
        }
      }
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
      const key = entry ? OFFICIAL_KEY : keyFor(repo);
      return place(fresh(id, entry?.displayName ?? name, key, sourceKey));
    },
    installExtensionFile: async (path) => {
      await wait();
      const name = (path.split(/[/\\]/).pop() ?? 'extension').replace(/\.zip$/i, '');
      files += 1;
      const id = `file-${files}-${name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`;
      return place(fresh(id, name, keyFor(path), 'folder'));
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
      const ok = trusted(item.publisherKey);
      Object.assign(item, {
        version: bump(item.version),
        enabled: false,
        approval: ok ? 'changed' : 'refused',
        problem: ok ? CHANGED : UNTRUSTED,
      });
      changed();
      return structuredClone(item);
    },
    publisherFingerprint: async (key) => {
      if (!isKey(key.trim())) return null;
      let hash = 5381;
      let hex = '';
      for (let i = 0; hex.length < 32; i += 1) {
        hash = (hash * 33 + key.charCodeAt(i % key.length) + i) >>> 0;
        hex += hash.toString(16).padStart(8, '0');
      }
      return hex.slice(0, 32).toUpperCase().match(/.{4}/g)?.join(' ') ?? null;
    },
    pickExtensionZip: async () => 'C:\\Downloads\\lapis-extension-windows.zip',
  };
}
