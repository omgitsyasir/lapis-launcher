import { api, toEngineError } from '../api';
import { stepOrder } from '../conflict-logic';
import type { ConflictChoice, SyncConflict } from '../sync-types';
import type { EngineError, EngineEvent } from '../types';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';

/** The open save conflicts of every game, and which game's dialog is showing. */
class ConflictStore {
  list = $state<SyncConflict[]>([]);
  loaded = $state(false);
  /** The game whose conflict dialog is open. */
  dialogGame = $state<string | null>(null);
  count = $derived(this.list.length);
  #games = $derived(new Set(this.list.map((item) => item.gameId)));

  has(gameId: string): boolean {
    return this.#games.has(gameId);
  }

  /** The game's conflicts, oldest first: the order they are stepped through. */
  of(gameId: string): SyncConflict[] {
    return stepOrder(this.list.filter((item) => item.gameId === gameId));
  }

  async readAll(): Promise<void> {
    try {
      this.list = await api.listConflicts();
    } catch {
      // No engine to ask: there are simply no conflicts to show.
      this.list = [];
    }
    this.loaded = true;
  }

  open(gameId: string): void {
    this.dialogGame = gameId;
  }

  /** The engine's error when it refuses (the game is running, a save is missing), else null. */
  async resolve(conflictId: string, choice: ConflictChoice): Promise<EngineError | null> {
    try {
      const gameId = this.list.find((item) => item.id === conflictId)?.gameId;
      await api.resolveConflict(conflictId, choice);
      this.#drop(conflictId);
      if (gameId) void library.refresh(gameId);
      return null;
    } catch (caught) {
      return toEngineError(caught);
    }
  }

  apply(event: EngineEvent): void {
    if (event.type === 'conflictDetected') {
      void this.readAll();
      void library.refresh(event.gameId);
      const title = library.title(event.gameId);
      toasts.push(`Save conflict in ${title}`, 'warn', {
        label: 'Resolve',
        run: () => this.open(event.gameId),
      });
    } else if (event.type === 'conflictResolved') {
      this.#drop(event.conflictId);
      void library.refresh(event.gameId);
    }
  }

  #drop(conflictId: string): void {
    this.list = this.list.filter((item) => item.id !== conflictId);
  }
}

export const conflicts = new ConflictStore();
