import { api, toEngineError } from '../api';
import {
  applyProgress, applyReport, beginAttempt, emptyRun, failedText, gameRunningText, migrationRows,
  overallProgress, reconcileStoreId, runMigration, type MigrationRun, type UserSteam,
} from '../store-id-migration';
import type { MigrationPlan } from '../store-id-migration-types';
import type { EngineEvent } from '../types';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';
import { userIdentity } from './user-identity.svelte';

export const MIGRATION_NOTICE_TEXT = 'Finish moving your saves to your new Steam ID';

type Progress = Extract<EngineEvent, { type: 'storeIdMigrationProgress' }>;

/**
 * After a join, this device's Steam id may differ from the user's. The saves move once the user
 * agrees; until then (or when "Later") the old id keeps launching and the plan stays pending.
 */
class StoreIdMigrationStore {
  /** The plan waiting for the user, kept until it has been carried out. */
  pending = $state<MigrationPlan | null>(null);
  #user: UserSteam | null = null;
  dialogOpen = $state(false);
  running = $state(false);
  /** A failure that is not a per-game one (the engine refused, say). */
  problem = $state<string | null>(null);
  run = $state<MigrationRun>(emptyRun());
  #reconciling = false;

  rows = $derived(
    this.pending
      ? migrationRows(this.pending, this.run, (id) => library.find(id)?.title ?? id)
      : [],
  );
  share = $derived(overallProgress(this.rows));
  blocked = $derived(this.rows.filter((row) => row.state === 'blocked'));
  failed = $derived(this.rows.filter((row) => row.state === 'failed'));

  /** After a join, once the identity is ready and its dataset has arrived: compare and adopt or ask. */
  async maybeReconcile(): Promise<void> {
    const ready = userIdentity.state?.state === 'ready';
    if (this.#reconciling || !userIdentity.joining || !ready || !userIdentity.arrived.includes('identity')) return;
    this.#reconciling = true;
    try {
      const result = await reconcileStoreId(api);
      if (result.kind === 'pending') {
        this.pending = result.plan;
        this.#user = result.user;
        this.run = emptyRun();
        this.dialogOpen = true;
      }
      userIdentity.joinSettled();
    } catch (caught) {
      // The old id keeps launching; try again on the next event.
      this.problem = toEngineError(caught).message;
    } finally {
      this.#reconciling = false;
    }
  }

  /** The `storeIdMigrationProgress` event. */
  progress(event: Progress): void {
    this.run = applyProgress(this.run, event);
  }

  open(): void {
    this.dialogOpen = true;
  }

  /** "Later": the plan stays and shows as a notice; no store identity is set. */
  postpone(): void {
    this.dialogOpen = false;
  }

  /** "Move my saves", "Try again" and "Retry" are the same call: core resumes. */
  async start(): Promise<void> {
    if (!this.pending || !this.#user || this.running) return;
    this.running = true;
    this.problem = null;
    this.run = beginAttempt(this.run);
    const outcome = await runMigration(api, this.pending, this.#user);
    this.running = false;
    if (outcome.kind === 'done') {
      this.pending = null;
      this.dialogOpen = false;
      toasts.push('Your saves now use your new Steam ID.', 'info');
    } else if (outcome.kind === 'running') {
      this.run = { ...this.run, blocked: outcome.gameIds };
      this.problem = gameRunningText(outcome.gameIds.map((id) => library.find(id)?.title ?? id));
    } else {
      if (outcome.report) this.run = applyReport(this.run, outcome.report);
      this.problem = outcome.message || failedText(this.failed.length);
    }
  }
}

export const storeIdMigration = new StoreIdMigrationStore();
