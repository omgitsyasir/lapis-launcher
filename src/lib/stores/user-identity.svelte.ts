import { api, toEngineError } from '../api';
import { IDENTITY_UNAVAILABLE } from '../adapter/tauri-user-identity';
import type { EngineError } from '../types';
import type { IdentityState } from '../user-identity-types';
import { welcomeGate, type WelcomeStatus } from '../welcome-gate';
import { library } from './library.svelte';

const STATUS_KEY = 'lapis.welcome';

function readStatus(): WelcomeStatus {
  try {
    const value = localStorage.getItem(STATUS_KEY);
    return value === 'dismissed' || value === 'done' ? value : 'pending';
  } catch {
    return 'pending';
  }
}

function remember(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Private mode or a full disk: the choice lasts until the window closes.
  }
}

class UserIdentityStore {
  state = $state<IdentityState | null>(null);
  loading = $state(false);
  error = $state<EngineError | null>(null);
  /** The engine has no user identity (yet): nothing about it is shown. */
  unavailable = $state(false);
  status = $state<WelcomeStatus>(readStatus());
  wizardOpen = $state(false);

  gate = $derived(
    welcomeGate({
      unavailable: this.unavailable,
      state: this.state,
      status: this.status,
      libraryLoaded: library.loaded,
      games: library.games.length,
    }),
  );

  async load(): Promise<void> {
    this.loading = true;
    try {
      this.state = await api.userIdentity();
    } catch (caught) {
      const failed = this.#failed(caught);
      if (!this.unavailable) this.error = failed;
    } finally {
      this.loading = false;
    }
  }

  open(): void {
    this.wizardOpen = true;
  }

  /** Closing before an identity exists leaves it pending; afterwards the wizard is finished. */
  close(): void {
    this.wizardOpen = false;
    this.#setStatus(this.state?.state === 'ready' ? 'done' : 'dismissed');
  }

  finish(): void {
    this.#setStatus('done');
  }

  /** The identity and the name. */
  async createNew(name: string): Promise<EngineError | null> {
    return this.#guard(async () => {
      // A retry after a later step failed finds the identity already made: resume, don't recreate.
      const made = this.state?.state === 'ready' ? this.state : await api.createIdentity();
      if (made.state !== 'ready') return;
      this.state = made;
      await api.setProfileName(name.trim());
    });
  }

  #setStatus(status: WelcomeStatus): void {
    this.status = status;
    remember(STATUS_KEY, status);
  }

  #failed(caught: unknown): EngineError {
    const error = toEngineError(caught);
    if (error.code === IDENTITY_UNAVAILABLE) this.unavailable = true;
    return error;
  }

  async #guard(work: () => Promise<void>): Promise<EngineError | null> {
    try {
      await work();
      return null;
    } catch (caught) {
      return this.#failed(caught);
    }
  }
}

export const userIdentity = new UserIdentityStore();
