import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import type { CompatProbe, ProcessorStatus } from '../compat-types';
import { friendly } from '../play-errors';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';

export interface CompatInfo {
  probe: CompatProbe | null;
  processor: ProcessorStatus | null;
}

class CompatStore {
  cache = new SvelteMap<string, CompatInfo>();
  /** Bumped on every read of one game, so an older answer is dropped. */
  #turns = new Map<string, number>();

  /** Never throws: an adapter that cannot say leaves the values unknown. */
  async load(gameId: string): Promise<void> {
    const turn = (this.#turns.get(gameId) ?? 0) + 1;
    this.#turns.set(gameId, turn);
    const [probe, processor] = await Promise.all([
      api.probeGame(gameId).catch(() => null),
      api.processorStatus(gameId).catch(() => null),
    ]);
    if (this.#turns.get(gameId) === turn) this.cache.set(gameId, { probe, processor });
  }

  /** Probes the game's folder again and keeps the answer; an engine error shows as a toast. */
  async rescan(gameId: string): Promise<void> {
    try {
      const probe = await api.rescanGame(gameId);
      // An older read still in flight must not overwrite this answer.
      this.#turns.set(gameId, (this.#turns.get(gameId) ?? 0) + 1);
      this.cache.set(gameId, { probe, processor: this.cache.get(gameId)?.processor ?? null });
      toasts.push(`Re-scan finished for ${library.title(gameId)}.`, 'info');
    } catch (error) {
      toasts.push(friendly(toEngineError(error)), 'error');
    }
  }
}

export const compat = new CompatStore();
