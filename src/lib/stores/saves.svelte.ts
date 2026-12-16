import { SvelteSet } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { cloudState, type CloudState } from '../cloud-status';
import { shortId } from '../format';
import type { EngineError, SaveLineageEntry } from '../types';
import { activity } from './activity.svelte';
import { conflicts } from './conflicts.svelte';
import { library } from './library.svelte';
import { sync } from './sync.svelte';

const PER_GAME = 20;

// As the engine orders history: a restored entry keeps the original's savedAt.
const newestFirst = (a: SaveLineageEntry, b: SaveLineageEntry) =>
  Date.parse(b.recordedAt) - Date.parse(a.recordedAt);

/** Unique per history entry: a restore records the same saveId again. */
export const entryKey = (entry: SaveLineageEntry, index: number) =>
  `${entry.gameId}:${entry.saveId}:${entry.recordedAt}:${index}`;

class SavesStore {
  entries = $state<SaveLineageEntry[]>([]);
  /** Saves a conflict was reported for in this session. */
  conflictSaves = new SvelteSet<string>();
  #turns = new Map<string, number>();
  /** Why the histories could not be read, so they are not mistaken for empty ones. */
  error = $state<EngineError | null>(null);

  async readAll(): Promise<void> {
    const read = await api.listSaves(PER_GAME).catch((error: unknown) => {
      this.error = toEngineError(error);
      throw error;
    });
    this.error = null;
    this.entries = read.sort(newestFirst);
  }

  of(gameId: string): SaveLineageEntry[] {
    return this.entries.filter((entry) => entry.gameId === gameId);
  }

  /** The cloud-save state shown on the game page and library cards: the engine's `GameEntity.sync`,
   *  the open conflicts, and whether any remote carries saves. */
  cloudOf(gameId: string): CloudState {
    return cloudState({
      conflict: conflicts.has(gameId),
      sync: library.find(gameId)?.sync,
      carriesSaves: sync.carriesSaves,
    });
  }

  hasConflict(entry: SaveLineageEntry): boolean {
    return this.conflictSaves.has(`${entry.gameId}:${entry.saveId}`);
  }

  markConflict(gameId: string, saveId: string | null): void {
    if (saveId) this.conflictSaves.add(`${gameId}:${saveId}`);
  }

  async refresh(gameId: string): Promise<void> {
    const turn = (this.#turns.get(gameId) ?? 0) + 1;
    this.#turns.set(gameId, turn);
    try {
      const history = await api.saveHistory(gameId, PER_GAME);
      if (this.#turns.get(gameId) !== turn) return;
      const others = this.entries.filter((entry) => entry.gameId !== gameId);
      this.entries = [...others, ...history].sort(newestFirst);
    } catch (error) {
      activity.add('error', 'saves', `Could not read saves: ${toEngineError(error).message}`);
    }
  }

  drop(gameId: string): void {
    this.entries = this.entries.filter((entry) => entry.gameId !== gameId);
  }

  snapshot(gameId: string): Promise<void> {
    return library.act(gameId, 'backingUp', async () => {
      const result = await api.snapshotSaves({ gameId });
      await this.refresh(gameId);
      if (!result.fingerprint) return ['This game has no saves to snapshot yet.'];
      activity.add('info', 'saves', `${library.title(gameId)}: snapshot ${shortId(result.fingerprint)}`);
      const notes = result.skippedLinks.length ? ['Links among the saves are not included in the snapshot.'] : [];
      if (result.change === 'unchanged') notes.push('The saves have not changed since the last snapshot.');
      if (result.change === 'firstSeen') notes.push('This is the first snapshot of these saves.');
      return notes;
    });
  }

  restore(gameId: string, saveId: string): Promise<void> {
    return library.act(gameId, 'restoring', async () => {
      const result = await api.restoreSaves({ gameId }, saveId);
      await this.refresh(gameId);
      activity.add('info', 'saves', `${library.title(gameId)}: restored ${shortId(saveId)}`);
      return result.preserved ? [`Your previous saves were kept as ${shortId(result.preserved)}.`] : [];
    });
  }
}

export const saves = new SavesStore();
