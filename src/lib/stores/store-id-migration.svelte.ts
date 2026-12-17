import { api, toEngineError } from '../api';
import { STEAM_NAMESPACE } from '../store-id';
import { planSteamChange, saveLocalSteamId } from '../store-id-change';
import {
  adoptStoreId, applyProgress, applyReport, beginAttempt, compareStoreIds, emptyRun, failedText, gameRunningText,
  migrationRows, overallProgress, runMigration, type MigrationRun, type UserSteam,
} from '../store-id-migration';
import type { MigrationPlan } from '../store-id-migration-types';
import type { EngineEvent } from '../types';
import { friends } from './friends.svelte';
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
  /** Why the dialog is open: a join found different ids, or the user changed the Steam id. */
  reason = $state<'join' | 'change'>('join');
  /** False once core says it cannot compare or move store ids yet. */
  canMove = $state(true);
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
    if (!userIdentity.joining || !ready || !userIdentity.arrived.includes('identity')) return;
    if (await this.#compare('join')) userIdentity.joinSettled();
  }

  /**
   * On load and when the identity changes: a move that was postponed (or cut off by a restart) is
   * found again from the data and shown as a notice. A join still settling asks as usual.
   */
  async restore(): Promise<void> {
    if (userIdentity.state?.state !== 'ready') return;
    if (userIdentity.joining) {
      await userIdentity.readInitialSync();
      return this.maybeReconcile();
    }
    if (!this.pending) await this.#compare('restore');
  }

  /** True once the ids have been compared (adopted, planned, or nothing to do). */
  async #compare(reason: 'join' | 'restore'): Promise<boolean> {
    if (this.#reconciling) return false;
    this.#reconciling = true;
    try {
      const result = await compareStoreIds(api, reason);
      this.canMove = result.kind !== 'later';
      if (result.kind === 'pending') {
        this.pending = result.plan;
        this.#user = result.user;
        this.reason = 'join';
        this.run = emptyRun();
        this.problem = null;
        this.dialogOpen = result.dialog;
      }
      return result.kind !== 'later';
    } catch (caught) {
      // The old id keeps launching; try again on the next event.
      this.problem = toEngineError(caught).message;
      return false;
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

  /** A Steam ID64 the user typed or generated: applied at once when no saves move, else the dialog. */
  async change(steamId64: string): Promise<{ kind: 'same' | 'invalid' | 'applied' | 'pending'; message?: string }> {
    const planned = await planSteamChange(api, steamId64);
    if (planned.kind === 'same' || planned.kind === 'invalid') return planned;
    if (planned.kind === 'local') {
      this.canMove = false;
      try {
        await saveLocalSteamId(api, planned.user);
      } catch (caught) {
        return { kind: 'invalid', message: toEngineError(caught).message };
      }
      toasts.push('Your Steam ID was changed.', 'info');
      return { kind: 'applied' };
    }
    if (planned.kind === 'pending') {
      this.pending = planned.plan;
      this.#user = planned.user;
      this.reason = 'change';
      this.run = emptyRun();
      this.dialogOpen = true;
      return { kind: 'pending' };
    }
    await api.setStoreId(STEAM_NAMESPACE, planned.user.accountId);
    await adoptStoreId(api, planned.user);
    toasts.push('Your Steam ID was changed.', 'info');
    void friends.refreshCollisions();
    return { kind: 'applied' };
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
    const outcome = await runMigration(api, this.pending, this.#user, this.reason === 'change');
    this.running = false;
    if (outcome.kind === 'done') {
      this.pending = null;
      this.dialogOpen = false;
      const changed = this.reason === 'change';
      toasts.push(changed ? 'Your Steam ID was changed.' : 'Your saves now use your new Steam ID.', 'info');
      if (changed) void friends.refreshCollisions();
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
