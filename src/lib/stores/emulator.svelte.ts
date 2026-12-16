import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import type { EmulatorStatus, PlayInfo } from '../play-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';

/** Each game's emulator binding and what is known about its protection. */
class EmulatorStore {
  status = new SvelteMap<string, EmulatorStatus>();
  info = new SvelteMap<string, PlayInfo>();
  errors = new SvelteMap<string, EngineError>();
  pending = new SvelteSet<string>();
  #turns = new Map<string, number>();

  async load(gameId: string): Promise<void> {
    const turn = (this.#turns.get(gameId) ?? 0) + 1;
    this.#turns.set(gameId, turn);
    try {
      const status = await api.emulatorStatus(gameId);
      if (this.#turns.get(gameId) !== turn) return;
      this.status.set(gameId, status);
      this.info.set(gameId, status.info);
    } catch (caught) {
      if (this.#turns.get(gameId) === turn) this.errors.set(gameId, toEngineError(caught));
    }
  }

  /** What `play_info` says; enough for the Suspend button. */
  async loadInfo(gameId: string): Promise<void> {
    try {
      this.info.set(gameId, await api.playInfo(gameId));
    } catch {
      this.info.delete(gameId);
    }
  }

  /**
   * `true` when bound; the error is kept for the section to show. `relink` lets a `prepare`
   * pack change the game's own id to `appId`; the library is then read again.
   */
  async bind(
    gameId: string, extensionId: string, appId: string, confirmed: boolean, relink = false,
  ): Promise<boolean> {
    const bound = await this.#change(gameId, 'Emulator bound', () =>
      api.bindEmulator(gameId, extensionId, appId, confirmed, relink),
    );
    if (bound) await library.refresh(gameId);
    return bound;
  }

  clear(gameId: string): Promise<boolean> {
    return this.#change(gameId, 'Emulator removed', () => api.clearEmulator(gameId));
  }

  async #change(gameId: string, said: string, work: () => Promise<EmulatorStatus>): Promise<boolean> {
    if (this.pending.has(gameId)) return false;
    this.pending.add(gameId);
    this.errors.delete(gameId);
    try {
      const status = await work();
      this.#turns.set(gameId, (this.#turns.get(gameId) ?? 0) + 1);
      this.status.set(gameId, status);
      this.info.set(gameId, status.info);
      library.feedback.delete(gameId);
      activity.add('info', 'launch', `${library.title(gameId)}: ${said}`);
      return true;
    } catch (caught) {
      const error = toEngineError(caught);
      this.errors.set(gameId, error);
      activity.add('error', 'launch', `${library.title(gameId)}: ${error.message} (${error.code})`);
      return false;
    } finally {
      this.pending.delete(gameId);
    }
  }
}

export const emulator = new EmulatorStore();
