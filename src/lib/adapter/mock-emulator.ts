// The emulator half of the mock engine: candidates, status and bind. It keeps the Rust rules
// (src-tauri/src/emulator_build.rs): only a pack that declares `prepare` can be bound; its
// binding has no files and may relink the game's canonical id to the app id the player typed.
// An older pack is refused with `emulator.packageTooOld`, a bad app id with `game.invalidId`.

import { mockRegistry, overlayDeclaration } from '../mock/registry.ts';
import type { EmulatorCandidate, EmulatorStatus, PlayInfo } from '../play-types';
import type { EngineError, EngineEvent, ExtensionsOverview, GameEntity } from '../types';

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

export const PREPARE_NOTE = 'The emulator writes its settings at launch.';
export const TOO_OLD =
  'This emulator package is too old: update it to a version that prepares its own settings.';

/** Core's relink would accept `steam:abc`, so the launcher checks the typed id first. */
export const validAppId = (id: string): boolean => /^(?!0+$)\d{1,10}$/.test(id);

export interface Binding {
  extensionId: string;
  appId: string;
  files: string[];
  notes?: string[];
}

export type RelinkDecision =
  | { kind: 'keep' }
  | { kind: 'relink'; canonicalId: string }
  | { kind: 'conflict'; existing: string };

/** What binding does to the game's canonical id so the emulator's app id matches it. */
export function relinkDecision(
  canonical: string, namespace: string, typed: string, relink: boolean,
): RelinkDecision {
  const existing = new RegExp(`^${namespace}:(\\d+)$`).exec(canonical)?.[1];
  if (existing === typed) return { kind: 'keep' };
  if (existing !== undefined && !relink) return { kind: 'conflict', existing };
  return { kind: 'relink', canonicalId: `${namespace}:${typed}` };
}

export interface EmulatorDeps {
  overview: ExtensionsOverview;
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
  role: (id: string) => string;
  info: (id: string) => PlayInfo;
  /** Core's relink_game: the canonical id changes, the uuid and metadata stay. */
  relink: (target: GameEntity, to: string) => void;
}

export interface MockEmulator {
  bindings: Map<string, Binding>;
  seed: (id: string) => void;
  status: (id: string) => EmulatorStatus;
  bind: (id: string, extensionId: string, appId: string, confirmed: boolean, relink: boolean) => EmulatorStatus;
  clear: (id: string) => EmulatorStatus;
}

export function createMockEmulator(deps: EmulatorDeps): MockEmulator {
  const { overview, game, emit, role, info } = deps;
  const bindings = new Map<string, Binding>();
  const seeded = new Set<string>();

  // The protected fixture arrives bound, so a launch can show the protected-title refusal.
  function seed(id: string): void {
    if (seeded.has(id)) return;
    seeded.add(id);
    if (role(id) === 'denuvo') {
      bindings.set(id, {
        extensionId: 'lapis-emu-steam',
        appId: '1245620',
        files: [],
        notes: [PREPARE_NOTE],
      });
    }
  }

  // As in Rust: the registry's role decides, a pack it omits is judged by its manifest.
  const emulators = () => {
    const registry = mockRegistry(overview);
    return overview.extensions
      .map((item) => ({ item, declared: overlayDeclaration(item, registry) }))
      .filter(({ item, declared }) => item.kind === 'Overlay' && declared.role === 'emulator');
  };

  // As in Rust: a pack that does not prepare is unusable, whatever else is wrong with it.
  const problemOf = (problem: string | null, prepare: boolean) => problem ?? (prepare ? null : TOO_OLD);

  function candidates(): EmulatorCandidate[] {
    return emulators().map(({ item, declared }) => ({
      id: item.id, displayName: item.displayName, version: item.version, enabled: item.enabled,
      problem: problemOf(item.problem, declared.prepare),
      usable: item.enabled && problemOf(item.problem, declared.prepare) === null,
      replaces: ['steam_api64.dll', 'steam_api.dll'],
      adds: ['bin/lapis-emu-steam.NOTICE.txt'],
      rulesReadable: true,
      emulates: declared.emulates,
      prepare: declared.prepare,
    }));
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

  function bind(
    id: string, extensionId: string, appId: string, confirmed: boolean, relink: boolean,
  ): EmulatorStatus {
    if (!confirmed) fail('emulator.notConfirmed', 'Confirm what the emulator will change first.');
    const typed = appId.trim();
    if (!validAppId(typed)) fail('game.invalidId', 'A Steam app id is 1 to 10 digits.');
    const target = game(id);
    if (!target.installDir) fail('emulator.notInstalled', 'Install the game before binding an emulator.');
    if (info(id).overlayBlocked.length) {
      fail('emulator.protected', `This game's protection rules out an emulator (${info(id).overlayBlocked.join('; ')}).`);
    }
    const pack = overview.extensions.find((item) => item.id === extensionId) ??
      fail('extension.notFound', 'That extension is not installed.');
    if (!emulators().some(({ item }) => item.id === pack.id)) fail('extension.notOverlay', 'That extension is not an emulator.');
    const chosen = candidates().find((item) => item.id === extensionId) ??
      fail('extension.notOverlay', 'That extension is not an emulator.');
    if (!chosen.usable) {
      if (pack.enabled && pack.problem === null && !chosen.prepare) fail('emulator.packageTooOld', TOO_OLD);
      fail('extension.notUsable', pack.problem ?? 'Enable this emulator in Extensions first.');
    }
    if (role(id) === 'noDll') fail('emulator.noTarget', 'This game has no Steam API library for the emulator to replace.');
    seeded.add(id);
    const namespace = chosen.emulates;
    const decision: RelinkDecision = namespace === null
      ? { kind: 'keep' }
      : relinkDecision(target.canonicalId, namespace, typed, relink);
    if (decision.kind === 'conflict') {
      fail('emulator.appIdConflict', `This game is ${namespace}:${decision.existing}; you chose ${namespace}:${typed}.`);
    }
    if (decision.kind === 'relink') {
      deps.relink(target, decision.canonicalId);
      emit({ type: 'gameChanged', gameId: id });
    }
    bindings.set(id, { extensionId, appId: typed, files: [], notes: [PREPARE_NOTE] });
    return status(id);
  }

  function clear(id: string): EmulatorStatus {
    seeded.add(id);
    bindings.delete(id);
    return status(id);
  }

  return { bindings, seed, status, bind, clear };
}
