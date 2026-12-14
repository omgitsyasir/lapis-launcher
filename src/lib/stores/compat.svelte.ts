import { SvelteMap } from 'svelte/reactivity';
import { api } from '../api';
import type { CompatProbe, ProcessorStatus } from '../compat-types';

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
}

export const compat = new CompatStore();
