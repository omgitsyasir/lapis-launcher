// Moving saves to the user's store id after a join (contract P9-core-04): comparing this
// device's Steam id with the user's, the rows the dialog shows, progress, and the run itself.
// The core shapes are read here and in the adapter only; components get rows.

import { NEEDS_CORE } from './pending-actions-logic.ts';
import { STEAM_NAMESPACE, accountIdFromSteamId64, steamId64FromAccountId } from './store-id.ts';
import type {
  EmbeddedCertainty, MigrationPlan, MigrationReport, MigrationStep,
} from './store-id-migration-types';
import type { Identity, PlayApi } from './play-types';
import type { UserIdentityApi, UserStoreIds } from './user-identity-types';

/** The user's Steam values, as synced on their profile. */
export interface UserSteam {
  accountId: string;
  steamId64: string;
}

export type StoreIdDecision = 'skip' | 'adopt' | 'migrate';

/** This device's emulator Steam account id (the low 32 bits), or null when it has none. */
export function localAccountId(steam: Pick<Identity, 'steamId64'> | null): string | null {
  if (!steam) return null;
  try {
    return String(accountIdFromSteamId64(steam.steamId64));
  } catch {
    return null;
  }
}

/** The user's Steam entry from the synced store ids, if there is one. */
export function userSteam(ids: UserStoreIds): UserSteam | null {
  const entry = ids.storeIds.find((item) => item.namespace === STEAM_NAMESPACE);
  if (!entry) return null;
  const identity = ids.storeIdentities.find((item) => item.platform === STEAM_NAMESPACE);
  const steamId64 = identity?.userId ?? steamId64FromAccountId(Number(entry.id));
  return { accountId: entry.id, steamId64 };
}

/** No Steam id on the user: nothing to do. The same id or none here: adopt. Otherwise saves may move. */
export function decideStoreId(local: string | null, user: UserSteam | null): StoreIdDecision {
  if (!user) return 'skip';
  return local === null || local === user.accountId ? 'adopt' : 'migrate';
}

export const embeddedWarning = (certainty: EmbeddedCertainty): string =>
  certainty === 'known'
    ? 'This game keeps your ID inside its save files, so its saves may not load after the change.'
    : 'This game may keep your ID inside its save files. Check that it still loads your saves.';

// Progress

export interface GameProgress {
  step: MigrationStep;
  done: number;
  total: number;
}

/** What the dialog knows of a run: each game's latest step, errors, and the games still running. */
export interface MigrationRun {
  steps: Record<string, GameProgress>;
  errors: Record<string, string>;
  blocked: string[];
}

export const emptyRun = (): MigrationRun => ({ steps: {}, errors: {}, blocked: [] });

export interface ProgressInput {
  gameId: string;
  step: MigrationStep;
  done: number;
  total: number;
}

export const applyProgress = (run: MigrationRun, event: ProgressInput): MigrationRun => ({
  ...run,
  steps: { ...run.steps, [event.gameId]: { step: event.step, done: event.done, total: event.total } },
});

/** The report is the last word on every game in it. */
export function applyReport(run: MigrationRun, report: MigrationReport): MigrationRun {
  const steps = { ...run.steps };
  const errors: Record<string, string> = {};
  for (const game of report.games) {
    steps[game.gameId] = { step: game.step, done: game.step === 'done' ? 1 : 0, total: 1 };
    if (game.error) errors[game.gameId] = game.error.message;
  }
  return { steps, errors, blocked: [] };
}

/** A new attempt: failed games run again, finished ones stay finished. */
export function beginAttempt(run: MigrationRun): MigrationRun {
  const steps = Object.fromEntries(Object.entries(run.steps).filter(([, p]) => p.step !== 'failed'));
  return { steps, errors: {}, blocked: [] };
}

// Rows

export type RowState = 'waiting' | 'working' | 'done' | 'failed' | 'blocked';

export interface MigrationRow {
  gameId: string;
  title: string;
  folders: string[];
  warning: string | null;
  state: RowState;
  error: string | null;
}

const finished = (step: MigrationStep | undefined): boolean => step === 'marked' || step === 'done';

function rowState(run: MigrationRun, gameId: string): RowState {
  const step = run.steps[gameId]?.step;
  if (finished(step)) return 'done';
  if (step === 'failed') return 'failed';
  if (run.blocked.includes(gameId)) return 'blocked';
  return step === 'snapshot' || step === 'rename' ? 'working' : 'waiting';
}

export function migrationRows(
  plan: MigrationPlan,
  run: MigrationRun,
  titleOf: (gameId: string) => string,
): MigrationRow[] {
  return plan.games.map(({ gameId, directories }) => {
    const certainty = plan.embedded.find((item) => item.gameId === gameId)?.certainty;
    return {
      gameId,
      title: titleOf(gameId),
      folders: directories.map((dir) => `${dir.from} \u2192 ${dir.to}`),
      warning: certainty ? embeddedWarning(certainty) : null,
      state: rowState(run, gameId),
      error: run.errors[gameId] ?? null,
    };
  });
}

/** 0..1: the share of the plan's games that are done. */
export function overallProgress(rows: Pick<MigrationRow, 'state'>[]): number {
  return rows.length === 0 ? 0 : rows.filter((row) => row.state === 'done').length / rows.length;
}

// Error text

export function gameRunningText(titles: string[]): string {
  const list = titles.length > 0 ? titles.join(', ') : 'the games that are running';
  return `Close ${list} first, then try again.`;
}

export const failedText = (failed: number): string =>
  `${failed === 1 ? 'One game' : `${failed} games`} could not be moved. The others are done. Retry to move the rest.`;

// The run

export type MigrationApi = Pick<
  UserIdentityApi,
  'storeIds' | 'planStoreIdMigration' | 'migrateStoreId' | 'setStoreIdentity' | 'setStoreId'
> &
  Pick<PlayApi, 'getIdentity' | 'setIdentity'>;

/**
 * Makes the user's Steam id this device's: the store identity, and the emulator's Steam identity
 * (name and language kept) so Settings > Identity and the user's store id never disagree.
 */
export async function adoptStoreId(api: MigrationApi, user: UserSteam): Promise<void> {
  await api.setStoreIdentity({ platform: STEAM_NAMESPACE, userId: user.steamId64, accountId: user.accountId });
  const current = await api.getIdentity().catch(() => null);
  if (current && current.steamId64 !== user.steamId64) {
    await api.setIdentity({ ...current, steamId64: user.steamId64, generated: false });
  }
}

export type Reconciled =
  | { kind: 'adopted' | 'nothing' }
  | { kind: 'pending'; plan: MigrationPlan; user: UserSteam };

/** After a join: adopt silently, or return the plan the user has to approve. */
export async function reconcileStoreId(api: MigrationApi): Promise<Reconciled> {
  const user = userSteam(await api.storeIds());
  const local = localAccountId(await api.getIdentity().catch(() => null));
  const decision = decideStoreId(local, user);
  if (!user || decision === 'skip') return { kind: 'nothing' };
  if (decision === 'adopt' || local === null) {
    await adoptStoreId(api, user);
    return { kind: 'adopted' };
  }
  const plan = await api.planStoreIdMigration(STEAM_NAMESPACE, local, user.accountId);
  if (plan.games.length === 0) {
    await adoptStoreId(api, user);
    return { kind: 'adopted' };
  }
  return { kind: 'pending', plan, user };
}

export type Comparison =
  | { kind: 'settled' }
  /** Saves would move. `dialog`: ask now (a join); otherwise only the notice (a restart). */
  | { kind: 'pending'; plan: MigrationPlan; user: UserSteam; dialog: boolean }
  /** Core cannot compare store ids yet: nothing is shown and nothing counts as settled. */
  | { kind: 'later' };

export async function compareStoreIds(api: MigrationApi, reason: 'join' | 'restore'): Promise<Comparison> {
  try {
    const result = await reconcileStoreId(api);
    if (result.kind !== 'pending') return { kind: 'settled' };
    return { kind: 'pending', plan: result.plan, user: result.user, dialog: reason === 'join' };
  } catch (caught) {
    if ((caught as { code?: unknown } | null)?.code === NEEDS_CORE) return { kind: 'later' };
    throw caught;
  }
}

export type MigrateOutcome =
  | { kind: 'done' }
  | { kind: 'running'; gameIds: string[] }
  | { kind: 'failed'; report: MigrationReport | null; message: string };

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null;

const gameIdsOf = (data: unknown): string[] =>
  isRecord(data) && Array.isArray(data.gameIds)
    ? data.gameIds.filter((id): id is string => typeof id === 'string')
    : [];

const reportOf = (data: unknown): MigrationReport | null =>
  isRecord(data) && isRecord(data.report) && Array.isArray(data.report.games)
    ? (data.report as unknown as MigrationReport)
    : null;

/** One attempt: move the saves, then (only on success) adopt the user's id. */
export async function runMigration(
  api: MigrationApi,
  plan: MigrationPlan,
  user: UserSteam,
  alsoSetStoreId = false,
): Promise<MigrateOutcome> {
  try {
    const report = await api.migrateStoreId(plan.namespace, plan.old, plan.new);
    if (!report.complete) return failure(report, 'Some saves could not be moved.');
    // A hand-made change: the user's synced store id moves too (after a join it already has).
    if (alsoSetStoreId) await api.setStoreId(STEAM_NAMESPACE, user.accountId);
    await adoptStoreId(api, user);
    return { kind: 'done' };
  } catch (caught) {
    const error = isRecord(caught) ? caught : {};
    const message = typeof error.message === 'string' ? error.message : 'The saves could not be moved.';
    if (error.code === 'migration.gameRunning') return { kind: 'running', gameIds: gameIdsOf(error.data) };
    if (error.code === 'migration.failed') return failure(reportOf(error.data), message);
    return { kind: 'failed', report: null, message };
  }
}

function failure(report: MigrationReport | null, message: string): MigrateOutcome {
  const failed = report?.games.filter((game) => game.step === 'failed').length ?? 0;
  return { kind: 'failed', report, message: failed > 0 ? failedText(failed) : message };
}
