// The launch pipeline's half of the mock engine: identity, emulator binding, suspend and
// resume, uninstall, and what a launch does to a bound game. It keeps the Rust rules.

import { fixtureRole } from '../mock/games';
import { mockRegistry, overlayDeclaration } from '../mock/registry';
import type { GameDetails } from '../media-types';
import type {
  EmulatorCandidate, EmulatorStatus, Identity, PlayApi, PlayInfo, UninstallChoice,
  UninstallItem, UninstallKept, UninstallPlan,
} from '../play-types';
import type {
  EngineError, EngineEvent, ExtensionsOverview, GameEntity, GameState, SaveLineageEntry,
} from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const STEAM_BASE = 76561197960265728n;
const LANGUAGES = ['english', 'german', 'french', 'spanish', 'japanese', 'russian', 'schinese'];
const ACHIEVEMENT_MS = 3000;

interface Binding {
  extensionId: string;
  appId: string;
  files: string[];
  notes?: string[];
}

export interface Host {
  games: () => GameEntity[];
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
  overview: ExtensionsOverview;
  details: () => Map<string, GameDetails>;
  saves: () => SaveLineageEntry[];
  record: (gameId: string, note: string | null) => string;
  move: (id: string, state: GameState) => void;
}

export interface MockPlay {
  api: PlayApi;
  /** Before the game starts: may refuse, and puts the emulator's layer on a bound game. */
  onLaunch: (gameId: string) => void;
  /** After the game exited: takes the layers off. */
  onExit: (gameId: string) => void;
}

const newSteamId = () => String(STEAM_BASE + BigInt(1 + Math.floor(Math.random() * 0x7ffffffe)));

export function createMockPlay(host: Host): MockPlay {
  const { game, emit, overview } = host;
  let identity: Identity = {
    accountName: 'Player', steamId64: newSteamId(), language: 'english', generated: true,
  };
  const bindings = new Map<string, Binding>();
  const timers = new Map<string, ReturnType<typeof setTimeout>>();
  const role = (id: string) => fixtureRole(host.games().findIndex((item) => item.id === id));
  const live = (state: GameState) => state === 'Running' || state === 'Suspended';

  // The protected fixture arrives bound, so a launch can show the protected-title refusal.
  const seeded = new Set<string>();
  function seed(id: string): void {
    if (seeded.has(id)) return;
    seeded.add(id);
    if (role(id) === 'denuvo') {
      // Also shows the "achievements did not fit" note the live status gives such a binding.
      bindings.set(id, {
        extensionId: 'lapis-emu-steam',
        appId: '1245620',
        files: files(['bin']),
        notes: [
          "5000 achievements are too many for the emulator's 256 KiB file limit; unlocks are still reported, but names and descriptions are not.",
        ],
      });
    }
  }

  const files = (dirs: string[]) =>
    dirs.flatMap((dir) =>
      ['steam_appid.txt', 'configs.user.ini', 'configs.app.ini'].map(
        (name) => `${dir ? `${dir}/` : ''}steam_settings/${name}`,
      ),
    );

  // As in Rust: the registry's role decides, a pack it omits is judged by its manifest.
  const emulators = () => {
    const registry = mockRegistry(overview);
    return overview.extensions
      .map((item) => ({ item, declared: overlayDeclaration(item, registry) }))
      .filter(({ item, declared }) => item.kind === 'Overlay' && declared.role === 'emulator');
  };

  function candidates(): EmulatorCandidate[] {
    return emulators().map(({ item, declared }) => ({
      id: item.id, displayName: item.displayName, version: item.version, enabled: item.enabled,
      problem: item.problem,
      usable: item.enabled && item.problem === null,
      replaces: ['steam_api64.dll', 'steam_api.dll'],
      adds: ['bin/lapis-emu-steam.NOTICE.txt'],
      rulesReadable: true,
      emulates: declared.emulates,
    }));
  }

  function info(id: string): PlayInfo {
    const target = game(id);
    const roleOf = role(id);
    return {
      overlayBlocked: roleOf === 'denuvo' ? ['invasive DRM: Denuvo'] : [],
      overlayAskFirst: false,
      protectionNotice: null,
      suspendRefusal: roleOf === 'multiplayer' ? 'it is multiplayer only' : null,
      canUninstall: target.capabilities.canUninstall,
      canConfigureOverlay: target.capabilities.canConfigureOverlay,
      installOrigin: target.installOrigin,
    };
  }

  function status(id: string): EmulatorStatus {
    seed(id);
    const target = game(id);
    const bound = bindings.get(id);
    const noDll = role(id) === 'noDll';
    const list = candidates();
    const pick = list.find((item) => item.usable) ?? list[0];
    const namespace = pick?.emulates ?? null;
    const appId = namespace === null
      ? null
      : new RegExp(`^${namespace}:(\\d+)$`).exec(target.canonicalId)?.[1] ?? null;
    return {
      binding: bound
        ? {
            extensionId: bound.extensionId, appId: bound.appId, confirmed: true,
            files: bound.files, notes: bound.notes ?? [],
          }
        : null,
      candidates: list,
      suggestedAppId: appId,
      info: info(id),
      targets: noDll || !target.installDir ? null : ['bin'],
      scanError: noDll || !target.installDir
        ? { code: target.installDir ? 'emulator.noTarget' : 'emulator.notInstalled',
            message: 'This game has no Steam API library for the emulator to replace.' }
        : null,
    };
  }

  function bind(id: string, extensionId: string, appId: string, confirmed: boolean): EmulatorStatus {
    if (!confirmed) fail('emulator.notConfirmed', 'Confirm what the emulator will change first.');
    const target = game(id);
    if (!/^(?!0+$)\d{1,10}$/.test(appId.trim())) fail('emulator.invalidAppId', 'A Steam app id is 1 to 10 digits.');
    if (!target.installDir) fail('emulator.notInstalled', 'Install the game before binding an emulator.');
    if (info(id).overlayBlocked.length) {
      fail('emulator.protected', `This game's protection rules out an emulator (${info(id).overlayBlocked.join('; ')}).`);
    }
    const pack = overview.extensions.find((item) => item.id === extensionId) ??
      fail('extension.notFound', 'That extension is not installed.');
    if (!emulators().some(({ item }) => item.id === pack.id)) fail('extension.notOverlay', 'That extension is not an emulator.');
    if (!candidates().find((item) => item.id === extensionId)?.usable) {
      fail('extension.notUsable', pack.problem ?? 'Enable this emulator in Extensions first.');
    }
    if (role(id) === 'noDll') fail('emulator.noTarget', 'This game has no Steam API library for the emulator to replace.');
    seeded.add(id);
    bindings.set(id, { extensionId, appId: appId.trim(), files: files(['bin']) });
    return status(id);
  }

  function onLaunch(id: string): void {
    seed(id);
    const target = game(id);
    const bound = bindings.get(id);
    if (bound) {
      if (info(id).overlayBlocked.length) {
        fail('overlay.protectedTitle', 'This title is protected, so the overlay was not applied.');
      }
      target.overlay.layers = [{
        providerKey: bound.extensionId, version: '1.0.0', appliedAt: new Date().toISOString(),
        files: bound.files.map((relativePath) => ({ relativePath, replacesOriginal: false })),
      }];
    }
    timers.set(id, setTimeout(() => unlock(id), ACHIEVEMENT_MS));
  }

  function unlock(id: string): void {
    timers.delete(id);
    if (game(id).state !== 'Running') return;
    const found = host.details().get(game(id).canonicalId)?.achievements.find((item) => !item.unlocked);
    if (found) found.unlocked = true;
    emit({
      type: 'achievementUnlocked', gameId: id,
      apiName: found?.id ?? 'ACH_FIRST_STEPS', unlockedAt: new Date().toISOString(),
    });
  }

  function onExit(id: string): void {
    clearTimeout(timers.get(id));
    timers.delete(id);
    game(id).overlay.layers = [];
  }

  function suspend(id: string, wanted: 'Running' | 'Suspended'): void {
    const target = game(id);
    if (!live(target.state)) fail('game.notRunning', 'The game is not running.');
    if (wanted === 'Suspended' && role(id) === 'multiplayer') {
      fail('game.suspendUnsupported', 'This game is multiplayer only and cannot be suspended.');
    }
    if (target.state === wanted) return;
    host.move(id, wanted);
    emit({ type: wanted === 'Suspended' ? 'gameSuspended' : 'gameResumed', gameId: id });
  }

  const MB = 1e6;

  function plan(id: string, choice: UninstallChoice): UninstallPlan {
    const target = game(id);
    if (live(target.state)) fail('game.running', 'Close the game first.');
    if (choice.files && target.installOrigin === 'Adopted' && !choice.allowAdopted) {
      fail('uninstall.adoptedInstall', "the game's files were added by hand and need allowAdopted to be deleted");
    }
    const dir = target.installDir ?? `C:\\Games\\${target.title}`;
    const items: UninstallItem[] = [];
    const kept: UninstallKept[] = [];
    if (choice.files) {
      items.push({ category: 'Files', path: dir, folder: true, bytes: target.installSizeBytes ?? 0 });
      items.push({ category: 'ConfigProfiles', path: `${dir}\\profiles`, folder: true, bytes: 0.2 * MB });
    }
    if (choice.saves) {
      items.push({ category: 'Saves', path: `C:\\Users\\you\\Saved Games\\${target.title}`, folder: true, bytes: 14 * MB });
      kept.push({ category: 'Saves', path: 'C:\\Users\\you\\Documents', reason: 'SharedFolder' });
    }
    if (choice.snapshots) {
      items.push({ category: 'Snapshots', path: `save history of ${target.title}`, folder: true, bytes: 9 * MB });
    }
    if (choice.media) {
      items.push({ category: 'Media', path: `media\\${target.canonicalId}`, folder: true, bytes: 31 * MB });
    }
    if (choice.files && !target.installDir) kept.push({ category: 'Files', path: dir, reason: 'Missing' });
    return {
      gameId: id, items, kept, safetySnapshot: choice.saves, removeRecord: choice.removeRecord,
      stateAfter: choice.removeRecord ? null : choice.files ? 'Available' : target.state,
    };
  }

  const api: PlayApi = {
    getIdentity: async () => ({ ...identity }),
    setIdentity: async (next) => {
      const name = next.accountName.trim();
      if (!name || name.length > 32 || /[=\n\r]/.test(name) || /^[[#;]/.test(name)) {
        fail('identity.invalid', 'The account name is 1 to 32 characters, without = or a leading [.');
      }
      const id = /^\d+$/.test(next.steamId64.trim()) ? BigInt(next.steamId64.trim()) - STEAM_BASE : 0n;
      if (id <= 0n || id >= 2n ** 32n) fail('identity.invalid', 'That is not a Steam ID64 of a personal account.');
      if (!LANGUAGES.includes(next.language) && !/^[a-z]+$/.test(next.language)) {
        fail('identity.invalid', 'That language is not one Steam knows.');
      }
      identity = { accountName: name, steamId64: next.steamId64.trim(), language: next.language, generated: false };
      return { ...identity };
    },
    regenerateSteamId: async () => {
      identity = { ...identity, steamId64: newSteamId(), generated: false };
      return { ...identity };
    },
    emulatorStatus: async (id) => status(id),
    bindEmulator: async (id, extensionId, appId, confirmed) => bind(id, extensionId, appId, confirmed),
    clearEmulator: async (id) => {
      seeded.add(id);
      bindings.delete(id);
      return status(id);
    },
    playInfo: async (id) => info(id),
    suspendGame: async (id) => suspend(id, 'Suspended'),
    resumeGame: async (id) => suspend(id, 'Running'),
    uninstallPlan: async (id, choice) => plan(id, choice),
    uninstallGame: async (id, choice) => {
      const planned = plan(id, choice);
      const target = game(id);
      const safetySaveId = choice.saves ? host.record(id, 'Before uninstalling') : null;
      if (choice.snapshots) {
        const history = host.saves();
        history.splice(0, history.length, ...history.filter((entry) => entry.gameId !== id || entry.saveId === safetySaveId));
      }
      if (choice.removeRecord) {
        host.games().splice(host.games().indexOf(target), 1);
        emit({ type: 'gameStateChanged', gameId: id, state: null });
      } else if (choice.files) {
        target.capabilities = { canPlay: false, canUninstall: false, canConfigureOverlay: false, setup: 'notInstalled' };
        target.installSizeBytes = null;
        host.move(id, 'Available');
      }
      return { gameId: id, removed: planned.items, kept: planned.kept, safetySaveId, recordRemoved: choice.removeRecord };
    },
  };
  return { api, onLaunch, onExit };
}
