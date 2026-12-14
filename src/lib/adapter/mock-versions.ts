// The version half of the mock engine: installed versions, update checks, pre-update
// snapshots and DLC switches, kept in memory. Fixed data, no clock, no randomness.

import { DLC, FIXED_AT, INSTALLED, LATEST, UNSUPPORTED, UPDATERS } from '../mock/version-fixtures.ts';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type { VersionApi, VersionCheck } from '../version-types';

function fail(code: string, message: string): never {
  throw { code, message } satisfies EngineError;
}

interface Host {
  game: (id: string) => GameEntity;
  emit: (event: EngineEvent) => void;
  /** A copy of the game as the window sees it. */
  show: (game: GameEntity) => GameEntity;
}

const BUILD_ID = /^[A-Za-z0-9._-]{1,64}$/;
const REASON = /^[a-z][A-Za-z0-9]{0,31}$/;
const DIGITS = /^[0-9]{1,20}$/;

/** Gives the sample games their version and DLC, once, when the library has loaded. */
export function seedVersions(games: GameEntity[]): void {
  for (const game of games) {
    const version = INSTALLED[game.id];
    if (version && game.version === undefined) game.version = structuredClone(version);
    const dlc = DLC[game.id];
    if (dlc && game.dlc === undefined) game.dlc = structuredClone(dlc);
    if (game.versionCheck === undefined && LATEST[game.id]) recordLatest(game);
  }
}

/** Stores the provider's answer on the game, with `updateAvailable` worked out. */
function recordLatest(target: GameEntity): VersionCheck {
  const latest = LATEST[target.id];
  if (!latest) return fail('metadata.noProvider', 'No metadata provider can report versions for this game.');
  target.versionCheck = {
    latestBuildId: latest.buildId, branch: latest.branch, depots: [], checkedAt: FIXED_AT,
    updateAvailable: false,
  };
  target.versionCheck = checked(target) ?? target.versionCheck;
  target.availableVersion = {
    buildId: latest.buildId, branch: latest.branch, label: null, updatedAt: FIXED_AT,
    depots: [], source: 'provider',
  };
  return target.versionCheck;
}

function invalid(what: string): never {
  return fail('version.invalid', `${what} can't be used.`);
}

/** The check, with `updateAvailable` worked out from the installed build. */
function checked(target: GameEntity): VersionCheck | null {
  const latest = target.versionCheck;
  if (!latest) return null;
  const installed = target.version?.buildId ?? null;
  return { ...latest, updateAvailable: installed !== null && installed !== latest.latestBuildId };
}

export function createMockVersions({ game, emit, show }: Host): VersionApi {
  const changed = (target: GameEntity): GameEntity => {
    emit({ type: 'gameChanged', gameId: target.id });
    return show(target);
  };

  return {
    setInstalledVersion: async (gameId, input) => {
      const target = game(gameId);
      if (input === null) {
        target.version = null;
      } else {
        if (!BUILD_ID.test(input.buildId)) invalid('buildId');
        const branch = input.branch?.trim() || null;
        if (branch !== null && !BUILD_ID.test(branch)) invalid('branch');
        for (const depot of input.depots) {
          if (!DIGITS.test(depot.depotId)) invalid('depotId');
          if (depot.manifestId !== null && !DIGITS.test(depot.manifestId)) invalid('manifestId');
        }
        target.version = {
          buildId: input.buildId, branch, label: input.label?.trim() || null,
          updatedAt: FIXED_AT, depots: structuredClone(input.depots), source: 'manual',
        };
      }
      if (target.versionCheck) target.versionCheck = checked(target);
      return changed(target);
    },
    checkLatestVersion: async (gameId) => {
      const target = game(gameId);
      if (UNSUPPORTED.has(target.id)) {
        fail('version.unsupported', 'The metadata provider does not report versions.');
      }
      const check = recordLatest(target);
      emit({ type: 'gameChanged', gameId: target.id });
      return structuredClone(check);
    },
    snapshotBeforeUpdate: async (gameId, reason) => {
      const target = game(gameId);
      if (!REASON.test(reason)) fail('saves.invalidReason', 'A reason is a lowercase letter, then up to 31 letters and digits.');
      if (!target.installDir) return { saveId: null, change: 'noSaves', reason };
      return { saveId: 'a1b2c3d4e5f60718', change: 'firstSeen', reason };
    },
    updateProvider: async (gameId) => UPDATERS.has(game(gameId).id),
    updateGame: async (gameId) => {
      const target = game(gameId);
      if (!UPDATERS.has(target.id)) fail('version.noUpdater', 'No update provider is installed.');
      const latest = target.availableVersion;
      if (!target.versionCheck?.updateAvailable || !latest) {
        fail('version.upToDate', 'The game is already up to date.');
      }
      target.version = { ...structuredClone(latest), label: null, updatedAt: FIXED_AT, source: 'provider' };
      target.versionCheck = checked(target);
      return changed(target);
    },
    setDlcActive: async (gameId, dlcId, active) => {
      const target = game(gameId);
      const entry = target.dlc?.find((item) => item.canonicalId === dlcId);
      if (!entry) fail('library.invalidDlc', 'No DLC has that canonical id.');
      entry.activeOverride = active;
      entry.active = active ?? entry.installed;
      return changed(target);
    },
  };
}
