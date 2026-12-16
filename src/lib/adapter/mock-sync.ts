// The mock's sync, remotes and devices: stateful, in memory, with the engine's error codes
// and the events the engine sends for each change.

import { resolveGameSync, settleGameSync } from './mock-game-sync.ts';
import { THIS_DEVICE, seedSync, type MockSyncState } from './mock-sync-seed.ts';
import {
  SECRET_KEYS, STORE_EXTENSION, STORE_SCHEMA, hasKeys, missingPaths, readyStatus, startStatus,
} from './mock-sync-schema.ts';
import { GROUP_EXTENSION, NOT_CONFIGURED } from '../sync-group.ts';
import { PROVIDER_NAMES, isOpenableUrl } from '../sync-logic.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type {
  Dataset, ExtensionProcess, RemoteDto, RemoteMethod, RemotePassReport, SyncApi,
} from '../sync-types';

type Deps = { games: () => GameEntity[]; emit: (event: EngineEvent) => void; empty: boolean };

const ALL: Dataset[] = ['library', 'playtime', 'achievements', 'history', 'configProfiles', 'saves'];
const ALLOWED: readonly string[] = ['authorize', 'test', 'unlock', 'lock', 'status'];
/** How long the mock's browser sign-in takes before the remote is connected. */
export const SIGN_IN_MS = 1500;
/** How long a sync pass takes in the mock, so the spinner can be seen. */
export const SYNC_MS = 600;

const now = () => new Date().toISOString();

const fail = (code: string, message: string, data?: unknown): never => {
  throw { code, message, ...(data === undefined ? {} : { data }) } satisfies EngineError;
};

const invalid = (paths: string[], message: string): never =>
  fail('sync.invalidRemoteConfig', message, { paths });

/** Moves the secrets of a typed config into the pointers the keychain would hold. */
function splitSecrets(config: Record<string, unknown>, held: string[]): {
  config: Record<string, unknown>; secretsSet: string[];
} {
  const rest = structuredClone(config);
  const pointers = new Set(held);
  for (const key of SECRET_KEYS) {
    if (!(key in rest)) continue;
    if (typeof rest[key] === 'string' && rest[key] !== '') pointers.add(`/${key}`);
    else pointers.delete(`/${key}`);
    delete rest[key];
  }
  return { config: rest, secretsSet: [...pointers].sort() };
}

/** What the device group remote can be put in, to show each header of the My devices section. */
export type GroupMood = 'degraded' | 'offline' | 'notConfigured';

export type MockSync = SyncApi & { setGroupMood: (mood: GroupMood) => void };

export function createMockSync({ games, emit, empty }: Deps): MockSync {
  let state: MockSyncState | null = null;
  const current = () => (state ??= seedSync(games(), empty));
  const remote = (id: string): RemoteDto =>
    current().remotes.find((item) => item.remoteId === id) ?? fail('sync.remoteNotFound', 'No such remote.');
  const changed = () => emit({ type: 'remotesChanged' });
  const processes = (): ExtensionProcess[] =>
    [...new Set(current().remotes.map((item) => item.extensionId))].sort().map((id) => ({
      id, kind: 'Remote', state: 'running', restarts: 0,
    }));
  const processEvent = (id: string, running: boolean) =>
    emit({ type: 'extensionProcessChanged', id, state: running ? 'running' : 'stopped', restarts: 0 });

  function checkConfig(config: Record<string, unknown>): void {
    const paths = missingPaths(config);
    if (paths.length > 0) invalid(paths, `The config is missing ${paths.join(', ')}.`);
  }

  function pass(item: RemoteDto): RemotePassReport {
    const base = { remoteId: item.remoteId, pulled: 0, pushed: 0, applied: 0, conflicts: [], missingBlobs: 0 };
    if (item.extensionId === GROUP_EXTENSION) return { ...base, state: 'synced' };
    if (item.status.state === 'ok') {
      item.lastSyncAt = now();
      return { ...base, state: 'synced' };
    }
    const code = item.status.code ?? 'remote.offline';
    const message = item.status.message ?? 'The remote could not be reached.';
    return { ...base, state: item.status.state === 'locked' ? 'locked' : 'authRequired', error: { code, message } };
  }

  const call = (item: RemoteDto, method: RemoteMethod, params: Record<string, unknown>): unknown => {
    switch (method) {
      case 'authorize': {
        if (item.status.state !== 'authRequired') return {};
        // The browser sign-in finishes on its own; the engine says so with remotesChanged.
        setTimeout(() => {
          if (!current().remotes.includes(item) || item.status.state !== 'authRequired') return;
          item.status = readyStatus(item.config);
          changed();
        }, SIGN_IN_MS);
        return { authUrl: 'https://example.com/' };
      }
      case 'unlock': {
        // `create: true` sets the first passphrase; `create: false` checks the one that is set.
        const passphrase = params.passphrase;
        if (typeof passphrase !== 'string' || passphrase === '') {
          fail('sync.remoteFailed', 'A passphrase is needed.', { code: 'remote.passphrase-needed' });
        }
        if (params.create === true && item.status.action !== 'create') {
          fail('sync.remoteFailed', 'A passphrase is already set.', { code: 'remote.passphrase-exists' });
        }
        if (params.create !== true && passphrase === 'wrong') {
          fail('sync.remoteFailed', 'The passphrase is wrong.', { code: 'remote.wrong-passphrase' });
        }
        if (item.status.state === 'locked') item.status = { state: 'ok' };
        changed();
        return {};
      }
      case 'lock':
        if (item.config.encryption === 'none') {
          fail('sync.remoteFailed', 'This remote is not encrypted.', { code: 'remote.not-encrypted' });
        }
        item.status = { state: 'locked', action: 'unlock', code: 'remote.locked' };
        changed();
        return {};
      case 'test':
        return { ok: item.status.state === 'ok' };
      default:
        return structuredClone(item.status);
    }
  };

  const MOODS: Record<GroupMood, RemoteDto['status']> = {
    degraded: { state: 'degraded', code: 'remote.member-offline', message: 'Some devices are offline.' },
    offline: { state: 'offline', code: 'remote.offline', message: 'The daemon cannot be reached.' },
    notConfigured: {
      state: 'error', action: 'editConfig', code: NOT_CONFIGURED, message: 'The control address is missing.',
    },
  };

  return {
    setGroupMood: (mood) => {
      const group = current().remotes.find((item) => item.extensionId === GROUP_EXTENSION);
      if (!group) return;
      group.status = { ...MOODS[mood] };
      changed();
    },
    syncStatus: async () => {
      const s = current();
      return {
        state: s.remotes.length === 0 ? 'disabled' : 'idle', deviceId: THIS_DEVICE, clock: 'mock-clock',
        pendingOps: empty ? 0 : 3, lastSyncAt: s.remotes.find((item) => item.lastSyncAt)?.lastSyncAt ?? null,
        conflicts: s.conflicts.length, missingBlobs: [...s.nodes.values()].flat().filter((n) => !n.blobsLocal).length,
        remotes: structuredClone(s.remotes),
      };
    },
    syncNow: async (remoteId) => {
      const targets = remoteId ? [remote(remoteId)] : current().remotes;
      const reports: RemotePassReport[] = [];
      for (const item of targets) emit({ type: 'syncStateChanged', state: 'syncing', remoteId: item.remoteId });
      await new Promise((done) => setTimeout(done, SYNC_MS));
      for (const item of targets) {
        const report = pass(item);
        emit({ type: 'syncStateChanged', state: report.state, remoteId: item.remoteId, error: report.error });
        reports.push(report);
      }
      settleGameSync(games(), emit);
      const failed = remoteId ? reports[0]?.error : undefined;
      if (failed) fail('sync.remoteFailed', failed.message, { code: failed.code });
      return { remotes: reports };
    },
    listConflicts: async (gameId) =>
      structuredClone(current().conflicts.filter((item) => !gameId || item.gameId === gameId)),
    resolveConflict: async (conflictId) => {
      const s = current();
      const found = s.conflicts.find((item) => item.id === conflictId) ?? fail('sync.conflictNotFound', 'No such conflict.');
      const game = games().find((item) => item.id === found.gameId);
      if (game?.state === 'Running') fail('game.running', 'Close the game first.');
      s.conflicts = s.conflicts.filter((item) => item !== found);
      resolveGameSync(game);
      const saveId = `merge-${conflictId}`;
      emit({ type: 'conflictResolved', conflictId, gameId: found.gameId, saveId, byDeviceId: THIS_DEVICE });
      emit({ type: 'gameChanged', gameId: found.gameId });
      return { saveId };
    },
    devices: async () => structuredClone(current().devices),
    setDeviceName: async (name) => {
      const trimmed = name.trim();
      if (trimmed === '' || new TextEncoder().encode(trimmed).length > 128 || /\p{Cc}/u.test(trimmed)) {
        fail('sync.invalidDeviceName', 'A device name is 1 to 128 bytes without control characters.');
      }
      const self = current().devices.find((item) => item.isThisDevice);
      if (!self || self.name === trimmed) return;
      self.name = trimmed;
      emit({ type: 'devicesChanged' });
    },
    forgetDevice: async (deviceId) => {
      const s = current();
      if (deviceId === THIS_DEVICE) fail('sync.thisDevice', 'This device cannot be forgotten.');
      if (!s.devices.some((item) => item.deviceId === deviceId)) return;
      s.devices = s.devices.filter((item) => item.deviceId !== deviceId);
      emit({ type: 'devicesChanged' });
    },
    saveNodes: async (gameId) => structuredClone(current().nodes.get(gameId) ?? []),
    fetchSave: async (gameId, saveId) => {
      const node = current().nodes.get(gameId)?.find((item) => item.saveId === saveId)
        ?? fail('saves.snapshotMissing', 'That snapshot is gone.');
      node.blobsLocal = true;
      emit({ type: 'saveFetchProgress', gameId, saveId, bytesDone: node.sizeBytes, bytesTotal: node.sizeBytes });
    },
    splitAlias: async () => fail('sync.notAnAlias', 'That record is not merged into another.'),
    pendingActions: async (gameId) => structuredClone(current().pending.get(gameId) ?? []),
    acceptActions: async (gameId, ids) => decide(gameId, ids),
    rejectActions: async (gameId, ids) => decide(gameId, ids),
    remotes: async () => structuredClone(current().remotes),
    addRemote: async (extensionId, config, name) => {
      if (extensionId !== STORE_EXTENSION) fail('extension.notFound', 'No such extension.');
      checkConfig(config);
      const s = current();
      const first = !s.remotes.some((item) => item.extensionId === extensionId);
      const stored = splitSecrets(config, []);
      const added: RemoteDto = {
        remoteId: `remote-${Math.random().toString(16).slice(2, 10)}`, extensionId,
        name: name?.trim() || PROVIDER_NAMES[stored.config.backend as keyof typeof PROVIDER_NAMES],
        datasets: [...ALL], config: stored.config, secretsSet: stored.secretsSet,
        secretStoreAvailable: true, lastSyncAt: null, status: startStatus(stored.config, stored.secretsSet),
      };
      s.remotes.push(added);
      changed();
      if (first) processEvent(extensionId, true);
      return structuredClone(added);
    },
    updateRemote: async (remoteId, config) => {
      const item = remote(remoteId);
      checkConfig(config);
      const stored = splitSecrets(config, item.secretsSet);
      const reauth = (stored.config.clientId ?? '') !== (item.config.clientId ?? '');
      item.config = stored.config;
      item.secretsSet = stored.secretsSet;
      if (reauth) item.status = startStatus(item.config, item.secretsSet);
      else if (item.status.action === 'editConfig' && hasKeys(item.config, item.secretsSet)) {
        item.status = readyStatus(item.config);
      }
      changed();
      return structuredClone(item);
    },
    renameRemote: async (remoteId, name) => {
      const item = remote(remoteId);
      const trimmed = name.trim();
      if (trimmed === '' || new TextEncoder().encode(trimmed).length > 128) {
        invalid(['/name'], 'A name is 1 to 128 bytes.');
      }
      item.name = trimmed;
      changed();
      return structuredClone(item);
    },
    setRemoteDatasets: async (remoteId, datasets) => {
      const item = remote(remoteId);
      const chosen = ALL.filter((dataset) => datasets.includes(dataset));
      if (chosen.length === 0) {
        invalid(['/datasets'], 'Pick datasets the remote carries.');
      }
      item.datasets = chosen;
      changed();
      return structuredClone(item);
    },
    removeRemote: async (remoteId) => {
      const item = remote(remoteId);
      const s = current();
      s.remotes = s.remotes.filter((other) => other !== item);
      changed();
      if (!s.remotes.some((other) => other.extensionId === item.extensionId)) {
        processEvent(item.extensionId, false);
      }
    },
    extensionProcesses: async () => processes(),
    remoteCall: async (extensionId, remoteId, method, params) => {
      if (!ALLOWED.includes(method)) {
        fail('extension.callNotAllowed', 'That method of a sync remote is not available to the window.');
      }
      const item = remote(remoteId);
      if (item.extensionId !== extensionId) fail('sync.remoteNotFound', 'No such remote.');
      return call(item, method, params ?? {});
    },
    oauthProviders: async () => ({ gdrive: true, onedrive: false, dropbox: true }),
    openExternalUrl: async (url) => {
      if (!isOpenableUrl(url)) fail('url.invalid', 'That is not a web address Lapis can open.');
      // The preview has no system browser to hand over to.
      globalThis.open?.(url, '_blank', 'noopener,noreferrer');
    },
    remoteSchema: async (extensionId) => {
      if (extensionId !== STORE_EXTENSION) fail('extension.notFound', 'That extension is not installed.');
      return structuredClone(STORE_SCHEMA);
    },
  };

  function decide(gameId: string, ids: string[]): void {
    const waiting = current().pending.get(gameId) ?? [];
    if (ids.some((id) => !waiting.some((item) => item.actionId === id))) {
      fail('sync.actionNotPending', 'One of those actions is not waiting for a decision.');
    }
    current().pending.set(gameId, waiting.filter((item) => !ids.includes(item.actionId)));
    emit({ type: 'gameChanged', gameId });
  }
}
