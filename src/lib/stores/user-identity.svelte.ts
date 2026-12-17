import { api, toEngineError } from '../api';
import { IDENTITY_UNAVAILABLE } from '../adapter/tauri-user-identity';
import { STEAM_NAMESPACE, chooseStoreId } from '../store-id';
import type { EngineError } from '../types';
import type { IdentityState, InitialDataset, JoinRequest } from '../user-identity-types';
import { library } from './library.svelte';

/** Launcher-owned (contract §8): where the user left the welcome wizard. */
export type WelcomeStatus = 'pending' | 'dismissed' | 'done';
export type WelcomePath = 'new' | 'join' | 'restore';
/** What the window shows: the full wizard, the one-off prompt, a Finish setup button, or nothing. */
export type WelcomeGate = 'wizard' | 'prompt' | 'finish' | 'none';

const STATUS_KEY = 'lapis.welcome';
const KIT_KEY = 'lapis.recoveryKit';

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
  /** Where the wizard starts when it opens from the prompt. */
  startAt = $state<WelcomePath | null>(null);
  /** Datasets of a fresh join that have arrived. */
  arrived = $state<InitialDataset[]>([]);

  gate = $derived.by<WelcomeGate>(() => {
    if (this.unavailable || this.state === null || this.state.state !== 'none') return 'none';
    if (this.status === 'dismissed') return 'finish';
    if (!library.loaded) return 'none';
    return library.games.length === 0 ? 'wizard' : 'prompt';
  });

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

  /** The `identityChanged` event. */
  changed(state: IdentityState): void {
    this.state = state;
  }

  /** The `initialSyncComplete` event. */
  datasetArrived(dataset: InitialDataset): void {
    if (!this.arrived.includes(dataset)) this.arrived = [...this.arrived, dataset];
  }

  async readInitialSync(): Promise<void> {
    try {
      const rows = await api.initialSyncStatus();
      for (const row of rows) if (row.done) this.datasetArrived(row.dataset);
    } catch {
      // The events still tick the list.
    }
  }

  open(path: WelcomePath | null = null): void {
    this.startAt = path;
    this.wizardOpen = true;
  }

  /** Closing before an identity exists leaves it pending; afterwards the wizard is finished. */
  close(): void {
    this.wizardOpen = false;
    this.startAt = null;
    this.#setStatus(this.state?.state === 'ready' ? 'done' : 'dismissed');
  }

  finish(): void {
    this.#setStatus('done');
  }

  /** "I'm new": the identity, the name, and the store id (an existing Steam identity keeps its id). */
  async createNew(name: string): Promise<EngineError | null> {
    return this.#guard(async () => {
      // A retry after a later step failed finds the identity already made: resume, don't recreate.
      const made =this.state?.state === 'ready' ? this.state : await api.createIdentity();
      if (made.state !== 'ready') return;
      this.state = made;
      await api.setProfileName(name.trim());
      const steam = await api.getIdentity().catch(() => null);
      const { accountId, steamId64 } = chooseStoreId(steam, made.userId);
      await api.setStoreId(STEAM_NAMESPACE, String(accountId));
      await api.setStoreIdentity({ platform: STEAM_NAMESPACE, userId: steamId64, accountId: String(accountId) });
    });
  }

  async restore(kit: string, passphrase: string): Promise<EngineError | null> {
    return this.#guard(async () => {
      this.state = await api.restoreIdentity(kit, passphrase);
    });
  }

  /** A join request: its code is shown by the caller. */
  async beginJoin(): Promise<{ request: JoinRequest | null; error: EngineError | null }> {
    let request: JoinRequest | null = null;
    this.arrived = [];
    const error = await this.#guard(async () => {
      request = await api.beginJoin();
    });
    return { request, error };
  }

  /** Withdraws our own request; nothing to report if it is already gone. */
  async cancelJoin(requestId: string): Promise<void> {
    await api.cancelJoin(requestId).catch(() => undefined);
  }

  /** The kit text for a passphrase, or why not. */
  async makeKit(passphrase: string): Promise<{ text: string | null; error: EngineError | null }> {
    let text: string | null = null;
    const error = await this.#guard(async () => {
      text = (await api.exportRecoveryKit(passphrase)).text;
      remember(KIT_KEY, new Date().toISOString());
    });
    return { text, error };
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
