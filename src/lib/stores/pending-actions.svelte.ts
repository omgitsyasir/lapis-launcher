import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { idsOf, needsCore } from '../pending-actions-logic';
import type { PendingAction } from '../sync-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';

/** Launch options another device wrote, which this device has not decided on yet. When the core
 *  in use does not have the calls (`lapis.needsCore`), nothing is shown and nothing is reported. */
class PendingActionsStore {
  #by = new SvelteMap<string, PendingAction[]>();
  /** The core cannot list or decide them. */
  unavailable = $state(false);
  /** The game whose review dialog is open. */
  dialogGame = $state<string | null>(null);
  /** Why the last decision on a game failed. */
  errors = new SvelteMap<string, EngineError>();
  busy = $state(false);

  of(gameId: string): PendingAction[] {
    return this.unavailable ? [] : (this.#by.get(gameId) ?? []);
  }

  async read(gameId: string): Promise<void> {
    if (this.unavailable) return;
    try {
      this.#by.set(gameId, await api.pendingActions(gameId));
    } catch (caught) {
      const error = toEngineError(caught);
      if (needsCore(error)) this.#missing();
      else activity.add('warn', 'launch', `Could not read launch options to review: ${error.message}`);
    }
  }

  /** Reads again a game that was read before. */
  reload(gameId: string): void {
    if (this.#by.has(gameId)) void this.read(gameId);
  }

  open(gameId: string): void {
    this.dialogGame = gameId;
  }

  close(): void {
    this.dialogGame = null;
  }

  accept = (gameId: string, ids: string[]) => this.#decide(gameId, ids, true);
  reject = (gameId: string, ids: string[]) => this.#decide(gameId, ids, false);
  acceptAll = (gameId: string) => this.accept(gameId, idsOf(this.of(gameId)));

  async #decide(gameId: string, ids: string[], accept: boolean): Promise<void> {
    if (this.busy || ids.length === 0) return;
    this.busy = true;
    this.errors.delete(gameId);
    try {
      await (accept ? api.acceptActions(gameId, ids) : api.rejectActions(gameId, ids));
      activity.add('info', 'launch', `${library.title(gameId)}: ${accept ? 'accepted' : 'rejected'} ${ids.length} launch option(s)`);
    } catch (caught) {
      const error = toEngineError(caught);
      if (needsCore(error)) this.#missing();
      else this.errors.set(gameId, error);
    } finally {
      this.busy = false;
    }
    await this.read(gameId);
    await library.refresh(gameId);
    if (this.of(gameId).length === 0 && this.dialogGame === gameId) this.close();
  }

  #missing(): void {
    this.unavailable = true;
    this.#by.clear();
    this.close();
  }
}

export const pendingActions = new PendingActionsStore();
