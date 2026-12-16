// Play privately for a game that is already running: the run's `private` attribute. The
// launcher sets `private: "true"` or removes it (never `private: "false"`); presence services
// such as lapis-discord show nothing for a private run.

import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { isPrivate, privateChange } from '../run-privacy';
import type { EngineError } from '../types';

class RunPrivacyStore {
  /** By game id: whether its live run is private. Absent until read. */
  private = new SvelteMap<string, boolean>();
  pending = new SvelteMap<string, boolean>();
  errors = new SvelteMap<string, EngineError>();

  async read(gameId: string): Promise<void> {
    try {
      this.private.set(gameId, isPrivate(await api.runAttributes(gameId)));
      this.errors.delete(gameId);
    } catch {
      // No live run (it just ended): nothing to show.
      this.private.delete(gameId);
    }
  }

  async set(gameId: string, on: boolean): Promise<void> {
    this.pending.set(gameId, true);
    try {
      this.private.set(gameId, isPrivate(await api.setRunAttributes(gameId, privateChange(on))));
      this.errors.delete(gameId);
    } catch (error) {
      this.errors.set(gameId, toEngineError(error));
    } finally {
      this.pending.delete(gameId);
    }
  }

  /** `runAttributesChanged`: another writer (the HUD, a script) changed the run. */
  changed(gameId: string, attributes: Record<string, string>): void {
    this.private.set(gameId, isPrivate(attributes));
  }

  /** The run ended: its attributes went with it. */
  forget(gameId: string): void {
    this.private.delete(gameId);
    this.errors.delete(gameId);
  }
}

export const runPrivacy = new RunPrivacyStore();
