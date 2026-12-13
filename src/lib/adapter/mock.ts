import { mockExtensions } from '../mock/extensions';
import { dumpUrl, loadLibrary, type MockMode } from '../mock/library';
import { mockPlaytime } from '../mock/stats';
import { createMockEdit } from './mock-edit';
import type {
  EngineError, EngineEvent, ExtensionsOverview, GameEntity, GameState,
  LapisApi, SaveLineageEntry, TransferJob, TransferState,
} from '../types';
import type { GameDetails } from '../media-types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const now = () => new Date().toISOString();
const newSaveId = () => Math.random().toString(16).slice(2, 10);

/** The engine as a browser preview sees it: the same shapes and events, kept in memory. */
export function createMockApi(mode: MockMode): LapisApi {
  const empty = mode === 'empty';
  let games: GameEntity[] = [];
  let jobs: TransferJob[] = [];
  let saves: SaveLineageEntry[] = [];
  let details = new Map<string, GameDetails>();
  const ready = loadLibrary(mode).then((library) => {
    ({ games, jobs, saves, details } = library);
  });
  const overview: ExtensionsOverview = empty
    ? { extensions: [], errors: [], publishers: [] }
    : mockExtensions();
  const handlers = new Set<(event: EngineEvent) => void>();

  // Events arrive after the call that caused them, as they do from the engine.
  const emit = (event: EngineEvent) =>
    setTimeout(() => handlers.forEach((handler) => handler(structuredClone(event))), 0);

  const game = (id: string) =>
    games.find((item) => item.id === id) ?? fail('game.notFound', 'No such game.');
  const job = (id: string) =>
    jobs.find((item) => item.id === id) ?? fail('transfer.notFound', 'No such transfer.');
  const extension = (id: string) =>
    overview.extensions.find((item) => item.id === id) ??
    fail('extension.notFound', 'No such extension.');
  const problem = (id: string) => overview.errors.some((error) => error.extensionId === id);
  const changedExtensions = () => emit({ type: 'extensionsChanged' });

  function move(id: string, state: GameState): void {
    const target = game(id);
    target.state = state;
    target.capabilities.canPlay = state === 'Installed';
    emit({ type: 'gameStateChanged', gameId: id, state });
  }

  function settle(id: string, state: TransferState, allowed: TransferState[]): TransferJob {
    const target = job(id);
    if (!allowed.includes(target.state)) {
      fail('transfer.invalidState', `The transfer is ${target.state}.`);
    }
    Object.assign(target, { state, updatedAt: now(), error: null });
    target.bytesPerSecond = state === 'Running' ? 38_000_000 : null;
    emit({ type: 'transferChanged', job: target });
    return structuredClone(target);
  }

  function record(gameId: string, note: string | null): string {
    const saveId = newSaveId();
    const at = now();
    saves.unshift({
      gameId, saveId, note,
      provider: 'local', parentSaveId: null, deviceId: 'preview', savedAt: at, recordedAt: at,
    });
    return saveId;
  }

  const notRunning = (id: string) => {
    if (game(id).state === 'Running') fail('game.running', 'Close the game first.');
  };

  function stop(gameId: string): void {
    if (game(gameId).state !== 'Running') fail('game.notRunning', 'The game is not running.');
    const devices = game(gameId).playtime.devices;
    const entry = (devices.preview ??= { seconds: 0, sessions: 0, firstPlayed: now(), lastPlayed: null });
    Object.assign(entry, { seconds: entry.seconds + 60, sessions: entry.sessions + 1, lastPlayed: now() });
    move(gameId, 'Installed');
    const saveId = record(gameId, null);
    const summary = { exitCode: 0, playedSeconds: 60, saveId, notices: [], errors: [], detached: false };
    emit({ type: 'gameExited', gameId, summary });
  }

  return afterLoad(ready, {
    ...createMockEdit({ games: () => games, game, emit }),
    status: async () => ({ connected: true, error: null, report: null }),
    listGames: async () => structuredClone(games),
    getGame: async (id) => structuredClone(games.find((item) => item.id === id) ?? null),
    gameDetails: async (canonicalId) => structuredClone(details.get(canonicalId) ?? null),
    assetUrl: dumpUrl,
    launchGame: async ({ gameId }) => {
      if (!game(gameId).capabilities.canPlay) fail('game.notInstalled', 'The game is not installed.');
      move(gameId, 'Running');
      emit({ type: 'gameStarted', gameId, sessionId: null, pid: null });
      return { sessionId: null, pid: null, notices: [] };
    },
    stopGame: async (gameId) => stop(gameId),
    listTransfers: async (limit) => structuredClone(jobs.slice(0, limit)),
    pauseTransfer: async (id) => settle(id, 'Paused', ['Queued', 'Running']),
    resumeTransfer: async (id) => settle(id, 'Running', ['Paused', 'Interrupted', 'Cancelled', 'Failed']),
    cancelTransfer: async (id) =>
      settle(id, 'Cancelled', ['Queued', 'Running', 'Paused', 'Interrupted', 'Failed']),
    discardTransfer: async (id) => {
      job(id);
      jobs = jobs.filter((item) => item.id !== id);
      emit({ type: 'transferRemoved', id });
    },
    snapshotSaves: async ({ gameId }) => {
      notRunning(gameId);
      const fingerprint = record(gameId, 'Backed up by hand');
      return { fingerprint, change: 'unchanged', skippedLinks: [], conflictCopy: null };
    },
    restoreSaves: async ({ gameId }, saveId) => {
      notRunning(gameId);
      const restored =
        saves.find((entry) => entry.gameId === gameId && entry.saveId === saveId) ??
        fail('saves.snapshotMissing', 'That snapshot is gone.');
      const preserved = record(gameId, `Kept before restoring ${saveId}`);
      // As the engine does: the restored saveId goes into the history again.
      saves.unshift({ ...restored, parentSaveId: preserved, recordedAt: now(), note: 'restored' });
      return { diverged: false, preserved };
    },
    saveHistory: async (gameId, limit) =>
      structuredClone(saves.filter((entry) => entry.gameId === gameId).slice(0, limit)),
    listSaves: async (limit) => {
      const counts = new Map<string, number>();
      return structuredClone(
        saves.filter((entry) => {
          const seen = (counts.get(entry.gameId) ?? 0) + 1;
          counts.set(entry.gameId, seen);
          return seen <= limit;
        }),
      );
    },
    listExtensions: async () => structuredClone(overview),
    reloadExtensions: async () => void changedExtensions(),
    setExtensionEnabled: async (id, enabled) => {
      if (enabled && problem(id)) fail('extension.notUsable', 'Approve this extension first.');
      extension(id).enabled = enabled;
      changedExtensions();
    },
    approveExtension: async (id) => {
      extension(id);
      overview.errors = overview.errors.filter((error) => error.extensionId !== id);
      changedExtensions();
    },
    revokeExtensionApproval: async (id) => {
      // Like the engine, this leaves `enabled` alone.
      const { folder } = extension(id);
      if (!problem(id)) {
        overview.errors.push({ folder, extensionId: id, message: 'this version has not been approved' });
      }
      changedExtensions();
    },
    trustPublisher: async (key, name) => {
      if (!/^[A-Za-z0-9+/]+=*$/.test(key)) fail('extension.invalidPublisherKey', 'That is not a base64 key.');
      const others = overview.publishers.filter((item) => item.key !== key);
      overview.publishers = [...others, { key, name, addedAt: now() }];
      changedExtensions();
    },
    untrustPublisher: async (key) => {
      overview.publishers = overview.publishers.filter((item) => item.key !== key);
      changedExtensions();
    },
    playtimeDays: async () => (empty ? [] : mockPlaytime().days),
    subscribe: async (handler) => {
      handlers.add(handler);
      return () => void handlers.delete(handler);
    },
  });
}

/** Every call waits for the library to load; `assetUrl` needs none of it. */
function afterLoad(ready: Promise<void>, api: LapisApi): LapisApi {
  const { assetUrl, ...calls } = api;
  const waiting = Object.entries(calls).map(([name, call]) => {
    const run = call as (...args: unknown[]) => Promise<unknown>;
    return [name, (...args: unknown[]) => ready.then(() => run(...args))];
  });
  return { ...(Object.fromEntries(waiting) as typeof calls), assetUrl };
}
