import { api, toEngineError } from '../api';
import type { Identity } from '../play-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { ui } from './ui.svelte';

/** The fake Steam identity written into the emulator's settings. */
class IdentityStore {
  value = $state<Identity | null>(null);
  busy = $state(false);
  error = $state<EngineError | null>(null);
  /** Set when something asks for the Identity section; Settings takes it and clears it. */
  wanted = $state(false);

  /** Opens Settings on the Identity section. */
  show(): void {
    this.wanted = true;
    ui.settingsOpen = true;
  }

  async load(): Promise<void> {
    await this.#run(async () => (this.value = await api.getIdentity()));
  }

  async save(next: Identity): Promise<boolean> {
    return this.#run(async () => {
      this.value = await api.setIdentity(next);
      activity.add('info', 'launch', 'Steam identity saved');
    });
  }

  async regenerate(): Promise<boolean> {
    return this.#run(async () => {
      this.value = await api.regenerateSteamId();
      activity.add('info', 'launch', 'A new Steam ID was generated');
    });
  }

  async #run(work: () => Promise<unknown>): Promise<boolean> {
    this.busy = true;
    this.error = null;
    try {
      await work();
      return true;
    } catch (caught) {
      this.error = toEngineError(caught);
      return false;
    } finally {
      this.busy = false;
    }
  }
}

export const identity = new IdentityStore();
