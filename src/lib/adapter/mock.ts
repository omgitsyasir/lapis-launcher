import { SAMPLE_TOOLS } from '../mock/compat-fixtures';
import { mockExtensions } from '../mock/extensions';
import { mockDiscordProblems } from '../mock/discord-config';
import { dumpUrl, loadLibrary, type MockMode } from '../mock/library';
import { withMockP2p } from '../mock/p2p';
import { mockStartupReport } from '../mock/startup';
import { mockPlaytime } from '../mock/stats';
import { createMockCompat, seedCompat } from './mock-compat';
import { createMockDiscordStatus } from './mock-discord';
import { createMockDetails, withEffective } from './mock-details';
import { createMockAcquire } from './mock-acquire';
import { createMockAchievements } from './mock-achievements';
import { createMockConfigPaths } from './mock-config-paths';
import { createMockHostSettings } from './mock-host-settings';
import { createMockEdit } from './mock-edit';
import { createMockExtensionConfig } from './mock-extension-config';
import { createMockGameSettings } from './mock-game-settings';
import { createMockRunAttributes } from './mock-run-attributes';
import { createMockStorage } from './mock-storage';
import { seedGameSync } from './mock-game-sync';
import { createMockSync } from './mock-sync';
import { createMockInstalls } from './mock-installs';
import { createMockP2p } from './mock-p2p';
import { createMockProcessor } from './mock-processor';
import { createMockPlay } from './mock-play';
import { createMockScripts } from './mock-scripts';
import { createMockSearch } from './mock-search';
import { createMockSetup } from './mock-setup';
import { createMockFriendsStack } from './mock-friends';
import { friendsOptionsFromSearch } from './mock-friend-events';
import { sendSeeds } from './mock-friend-send';
import { createMockUserIdentity, identityOptionsFromSearch } from './mock-user-identity';
import { localAccountId } from '../store-id-migration';
import { mockUpdates } from './mock-updates';
import { createMockVersions, seedVersions } from './mock-versions';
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
    seedCompat(games);
    seedVersions(games);
    seedGameSync(games, empty);
  });
  const overview: ExtensionsOverview = empty
    ? { extensions: [], errors: [] }
    : withMockP2p(mockExtensions());
  const handlers = new Set<(event: EngineEvent) => void>();

  // Events arrive after the call that caused them, as they do from the engine.
  const emit = (event: EngineEvent) =>
    setTimeout(() => handlers.forEach((handler) => handler(structuredClone(event))), 0);

  const game = (id: string) =>
    games.find((item) => item.id === id) ?? fail('game.notFound', 'No such game.');
  const job = (id: string) =>
    jobs.find((item) => item.id === id) ?? fail('transfer.notFound', 'No such transfer.');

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
    // Emulator saves are not modelled in the mock; 'config' when a snapshot:true path is set.
    const snapshotted = game(gameId).configPaths?.some((rule) => rule.snapshot) ?? false;
    saves.unshift({
      gameId, saveId, note, label: null, sizeBytes: 14_200_000, conflict: false,
      categories: snapshotted ? ['save', 'config'] : ['save'],
      provider: 'local', parentSaveId: null, deviceId: 'preview', savedAt: at, recordedAt: at,
    });
    return saveId;
  }

  const notRunning = (id: string) => {
    if (game(id).state === 'Running') fail('game.running', 'Close the game first.');
  };

  // `move` and `record` are what the play half needs; it is built once the games are known.
  const play = createMockPlay({
    games: () => games, game, emit, overview, details: () => details, saves: () => saves, record, move,
  });

  const runAttributes = createMockRunAttributes({ game, emit });

  function stop(gameId: string): void {
    const live = game(gameId).state === 'Running' || game(gameId).state === 'Suspended';
    if (!live) fail('game.notRunning', 'The game is not running.');
    const devices = game(gameId).playtime.devices;
    const entry = (devices.preview ??= { seconds: 0, sessions: 0, firstPlayed: now(), lastPlayed: null });
    Object.assign(entry, { seconds: entry.seconds + 60, sessions: entry.sessions + 1, lastPlayed: now() });
    play.onExit(gameId);
    runAttributes.end(gameId);
    move(gameId, 'Installed');
    const saveId = record(gameId, null);
    const summary = { exitCode: 0, playedSeconds: 60, saveId, notices: [], errors: [], detached: false };
    emit({ type: 'gameExited', gameId, summary });
  }

  // The mock P2P follows the extension's switch, so it hears about every extension change.
  const installs = createMockInstalls(
    overview,
    (event) => {
      emit(event);
      if (event.type === 'extensionsChanged') p2p.sync();
    },
    () => games.some((item) => item.state === 'Running'),
  );
  const search = typeof window === 'undefined' ? '' : window.location.search;
  const friendOptions = friendsOptionsFromSearch(search);
  const p2p = createMockP2p(
    { games: () => games, game, jobs: () => jobs, overview, emit, installFile: installs.installExtensionFile },
    empty,
    sendSeeds(friendOptions.send),
  );

  const problems = mockDiscordProblems();
  const extensionConfig = createMockExtensionConfig({ overview, emit, problems });
  const discordStatus = createMockDiscordStatus({
    emit,
    problems,
    config: async () => (await extensionConfig.extensionConfig('lapis-discord')).value,
  });

  const { api: userIdentity } = createMockUserIdentity({
    emit,
    games: () => games,
    ...identityOptionsFromSearch(search),
  });
  // The profile and friends sit on the identity; its `setProfileName` also names the profile.
  const { api: friends } = createMockFriendsStack({
    emit,
    games: () => games,
    details: () => details,
    identity: userIdentity,
    ownSteamAccountId: async () => localAccountId(await play.api.getIdentity().catch(() => null)) ?? '',
    options: friendOptions,
  });
  const { setGroupMood, ...sync } = createMockSync({ games: () => games, emit, empty });

  return afterLoad(ready, {
    ...createMockEdit({ games: () => games, game, emit }),
    ...createMockAchievements({ game, emit }),
    ...createMockConfigPaths({ game, emit }),
    ...createMockDetails({ game, emit }),
    ...createMockCompat({ game, emit }),
    ...createMockProcessor({ game, emit, show: withEffective, tools: empty ? [] : SAMPLE_TOOLS, runMs: 1200 }),
    ...createMockVersions({ game, emit, show: withEffective }),
    ...createMockSetup({ games: () => games, game, emit }),
    ...createMockScripts({ game, emit }),
    ...installs,
    ...extensionConfig,
    ...discordStatus.api,
    setExtensionConfig: async (id, value) => {
      const stored = await extensionConfig.setExtensionConfig(id, value);
      await discordStatus.configSet(id);
      return stored;
    },
    ...createMockGameSettings({ game }),
    ...createMockHostSettings(),
    ...createMockStorage({ games: () => games, saves: () => saves }),
    ...runAttributes.api,
    ...createMockAcquire({ overview, games: () => games, jobs: () => jobs, emit, move }),
    ...p2p.api,
    ...userIdentity,
    ...friends,
    ...sync,
    // The device group follows the pairing service: off is offline, a moved daemon needs "Repair".
    p2pSetEnabled: async (enabled) => {
      await p2p.api.p2pSetEnabled(enabled);
      setGroupMood(enabled ? 'degraded' : 'offline');
    },
    p2pDevicePairAccept: async (codeOrUri, name) => {
      const result = await p2p.api.p2pDevicePairAccept(codeOrUri, name);
      if (name?.trim().toLowerCase().startsWith('moved')) setGroupMood('notConfigured');
      return result;
    },
    p2pDeviceSyncRepair: async () => {
      await p2p.api.p2pDeviceSyncRepair();
      setGroupMood('degraded');
      return 'ready';
    },
    // The live command forgets the device in the engine too, with the id the sync extension gave.
    p2pDeviceRemove: async (deviceId, engineDeviceId) => {
      await p2p.api.p2pDeviceRemove(deviceId, engineDeviceId);
      if (engineDeviceId) await sync.forgetDevice(engineDeviceId);
    },
    ...play.api,
    ...createMockSearch({ games: () => games, emit, overview }),
    ...mockUpdates,
    status: async () => ({
      connected: true, error: null, report: empty ? null : mockStartupReport(), notices: [],
    }),
    listGames: async () => games.map(withEffective),
    getGame: async (id) => {
      const found = games.find((item) => item.id === id);
      return found ? withEffective(found) : null;
    },
    gameDetails: async (canonicalId) => structuredClone(details.get(canonicalId) ?? null),
    assetUrl: dumpUrl,
    launchGame: async ({ gameId, attributes }) => {
      if (!game(gameId).capabilities.canPlay) fail('game.notInstalled', 'The game is not installed.');
      play.onLaunch(gameId, attributes);
      runAttributes.begin(gameId, attributes);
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
      const first = !saves.some((entry) => entry.gameId === gameId);
      const fingerprint = record(gameId, 'Backed up by hand');
      return { fingerprint, change: first ? 'firstSeen' : 'unchanged', skippedLinks: [], conflictCopy: null };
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
    playtimeDays: async (deviceId) => (empty ? [] : mockPlaytime(deviceId).days),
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
