// The mock's store-id side: the user's synced Steam id, and a migration of saves built from the
// library's real games. `?legacy-store=1` makes the ids differ (a running game blocks the first
// try); `?legacy-store=fail` makes one game fail at its rename once. Without a flag nothing moves.

import { STEAM_NAMESPACE, accountIdFromUserId, steamId64FromAccountId } from '../store-id.ts';
import { FIXTURE_USER_ID } from '../mock/identity-fixtures.ts';
import type {
  MigrationGameReport, MigrationPlan, MigrationReport, MigrationStep,
} from '../store-id-migration-types';
import type { EngineError, EngineEvent, GameEntity } from '../types';
import type { UserIdentityApi, UserStoreIds } from '../user-identity-types';

export type LegacyStore = 'none' | 'ok' | 'fail';

export interface MockStoreMigrationOptions {
  emit: (event: EngineEvent) => void;
  games: () => GameEntity[];
  legacy: LegacyStore;
  /** Gap between the steps of one game. */
  stepMs: number;
  /** Has a join completed? Then the user's ids are the fixture user's. */
  joined: () => boolean;
  /** What this device has been told, before any join. */
  own: () => UserStoreIds;
}

type MigrationApi = Pick<UserIdentityApi, 'storeIds' | 'planStoreIdMigration' | 'migrateStoreId'>;

const STEPS: MigrationStep[] = ['snapshot', 'rename', 'marked'];
const SAVES_ROOT = '%APPDATA%\\Lapis\\saves\\steam';
const MOST_GAMES = 3;

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

const failWith = (code: string, message: string, data: unknown): never => {
  throw { code, message, data } satisfies EngineError;
};

/** The fixture user's Steam values. */
export function fixtureStoreIds(): UserStoreIds {
  const accountId = String(accountIdFromUserId(FIXTURE_USER_ID));
  return {
    storeIds: [{ namespace: STEAM_NAMESPACE, id: accountId }],
    storeIdentities: [
      { platform: STEAM_NAMESPACE, userId: steamId64FromAccountId(Number(accountId)), accountId },
    ],
  };
}

type LibraryGame = ReturnType<MockStoreMigrationOptions['games']>[number];

const isLive = (game: LibraryGame): boolean => game.state === 'Running' || game.state === 'Suspended';

/** Whether the library shows this game as running, so the preview never blocks on a stopped one. */
const live = (all: LibraryGame[], gameId: string): boolean =>
  all.some((game) => game.id === gameId && isLive(game));

/** The first stopped games plus the library's running game, if any, last. */
function pickGames(all: LibraryGame[]): LibraryGame[] {
  const running = all.find(isLive);
  const stopped = all.filter((game) => !isLive(game)).slice(0, running ? MOST_GAMES - 1 : MOST_GAMES);
  return running ? [...stopped, running] : stopped;
}

export function createMockStoreMigration(options: MockStoreMigrationOptions): MigrationApi {
  const { emit, legacy, stepMs } = options;
  const finished = new Set<string>();
  let blockedOnce = false;
  let failedOnce = false;

  function plan(oldId: string, newId: string): MigrationPlan {
    const picked = legacy === 'none' ? [] : pickGames(options.games());
    const embedded: MigrationPlan['embedded'] = [];
    if (picked[0]) embedded.push({ gameId: picked[0].id, certainty: 'known' });
    if (picked[1]) embedded.push({ gameId: picked[1].id, certainty: 'likely' });
    return {
      namespace: STEAM_NAMESPACE,
      old: oldId,
      new: newId,
      games: picked.map((game, at) => ({
        gameId: game.id,
        directories: [
          { from: `${SAVES_ROOT}\\${oldId}\\${game.title}`, to: `${SAVES_ROOT}\\${newId}\\${game.title}` },
          ...(at === 0
            ? [{ from: `${SAVES_ROOT}\\${oldId}\\settings`, to: `${SAVES_ROOT}\\${newId}\\settings` }]
            : []),
        ],
      })),
      embedded,
    };
  }

  const progress = (gameId: string, step: MigrationStep, total: number): void =>
    emit({
      type: 'storeIdMigrationProgress', namespace: STEAM_NAMESPACE, gameId, step,
      done: finished.size, total,
    });

  async function migrate(oldId: string, newId: string): Promise<MigrationReport> {
    const { games, ...rest } = plan(oldId, newId);
    const running = games.find((entry) => live(options.games(), entry.gameId));
    if (legacy === 'ok' && !blockedOnce && running) {
      blockedOnce = true;
      failWith('migration.gameRunning', 'A game is running.', { gameIds: [running.gameId] });
    }
    const victim = legacy === 'fail' && !failedOnce ? games[Math.min(1, games.length - 1)] : undefined;
    const report: MigrationGameReport[] = [];
    for (const { gameId, directories } of games) {
      if (finished.has(gameId)) {
        report.push({ gameId, step: 'done', renamed: directories });
        continue;
      }
      let step: MigrationStep = 'pending';
      for (const next of STEPS) {
        await sleep(stepMs);
        if (victim?.gameId === gameId && next === 'rename') {
          step = 'failed';
          break;
        }
        step = next;
        if (next === 'marked') finished.add(gameId);
        progress(gameId, next, games.length);
      }
      if (step === 'failed') {
        progress(gameId, 'failed', games.length);
        report.push({
          gameId, step, renamed: [],
          error: { code: 'migration.renameFailed', message: 'The folder is in use by another program.' },
        });
      } else {
        report.push({ gameId, step: 'done', renamed: directories });
      }
    }
    const complete = report.every((game) => game.step === 'done');
    if (!complete) failedOnce = true;
    const result: MigrationReport = { ...rest, games: report, complete };
    if (!complete) failWith('migration.failed', 'Some saves could not be moved.', { report: result });
    return result;
  }

  return {
    storeIds: async () => structuredClone(options.joined() ? fixtureStoreIds() : options.own()),
    planStoreIdMigration: async (_namespace, oldId, newId) => plan(oldId, newId),
    migrateStoreId: async (_namespace, oldId, newId) => migrate(oldId, newId),
  };
}
