import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import type { GameDetails } from '../media-types';
import { activity } from './activity.svelte';

class DetailsStore {
  cache = new SvelteMap<string, GameDetails | null>();
  /** Bumped on every read of one game, so an older answer is dropped. */
  #turns = new Map<string, number>();

  async load(canonicalId: string): Promise<void> {
    const turn = (this.#turns.get(canonicalId) ?? 0) + 1;
    this.#turns.set(canonicalId, turn);
    try {
      const details = await api.gameDetails(canonicalId);
      if (this.#turns.get(canonicalId) === turn) this.cache.set(canonicalId, details);
    } catch (error) {
      // Nothing came back: the page shows what it has instead of loading forever.
      if (!this.cache.has(canonicalId)) this.cache.set(canonicalId, null);
      activity.add('warn', 'library', `Could not read store data: ${toEngineError(error).message}`);
    }
  }

  /** Reads again what is cached; a game nobody has opened is left alone. */
  invalidate(canonicalId: string): void {
    if (this.cache.has(canonicalId)) void this.load(canonicalId);
  }
}

export const details = new DetailsStore();
