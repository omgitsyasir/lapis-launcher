import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import type { AddGameInput, RefreshResult } from '../edit-types';
import type { EngineError, GameEntity } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';

export type RefreshState =
  | { status: 'idle' }
  | { status: 'running' }
  | { status: 'error'; error: EngineError }
  | { status: 'done'; provider: string; skipped: string[] };

const IDLE: RefreshState = { status: 'idle' };

class LibraryEditStore {
  #refresh = new SvelteMap<string, RefreshState>();

  refreshOf(id: string): RefreshState {
    return this.#refresh.get(id) ?? IDLE;
  }

  /** Asks the provider; the game and its details are read again by the `gameChanged` event. */
  async startRefresh(id: string, replace: boolean): Promise<void> {
    if (this.refreshOf(id).status === 'running') return;
    this.#refresh.set(id, { status: 'running' });
    try {
      const result: RefreshResult = await api.refreshMetadata(id, replace);
      this.#refresh.set(id, { status: 'done', provider: result.provider, skipped: result.skipped });
      activity.add('info', 'library', `${library.title(id)}: metadata refreshed`);
      await library.refresh(id);
    } catch (caught) {
      const error = toEngineError(caught);
      this.#refresh.set(id, error.code === 'metadata.cancelled' ? IDLE : { status: 'error', error });
    }
  }

  async cancelRefresh(id: string): Promise<void> {
    try {
      await api.cancelMetadataRefresh(id);
    } catch (caught) {
      this.#refresh.set(id, { status: 'error', error: toEngineError(caught) });
    }
  }

  /** The new game, or the engine's error for the dialog to show. */
  async addGame(input: AddGameInput): Promise<GameEntity | EngineError> {
    try {
      const game = await api.addLocalGame(input);
      activity.add('info', 'library', `Added ${game.title}`);
      await library.refresh(game.id);
      return game;
    } catch (caught) {
      return toEngineError(caught);
    }
  }
}

export const libraryEdit = new LibraryEditStore();

export const isGame = (result: GameEntity | EngineError): result is GameEntity => 'id' in result;
