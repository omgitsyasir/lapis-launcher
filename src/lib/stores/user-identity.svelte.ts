import { api, toEngineError } from '../api';
import { IDENTITY_UNAVAILABLE } from '../adapter/tauri-user-identity';
import {
  JOIN_LOST_TEXT, clearSettling, forgetJoin, isSettling, joinArrived, pendingJoin, rememberJoin, resumeJoin,
  type JoinStorage,
} from '../join-resume';
import { claimStoreId } from '../store-id-change';
import type { EngineError } from '../types';
import type { IdentityState, InitialDataset, JoinRequest } from '../user-identity-types';
import { library } from './library.svelte';

/** Launcher-owned (contract §8): where the user left the welcome wizard. */
export type WelcomeStatus = 'pending' | 'dismissed' | 'done';
export type WelcomePath = 'new' | 'join' | 'restore';
/** What the window shows: the full wizard, the one-off prompt, a Finish setup button, or nothing. */
export type WelcomeGate = 'wizard' | 'prompt' | 'finish' | 'none';

const STATUS_KEY = 'lapis.welcome';
/** Host settings key: when the user made a recovery kit (ISO date). */
export const KIT_MADE_KEY = 'identity.recoveryKitMadeAt';

/** Looked up per call: merely naming `localStorage` can throw. */
const joinStorage: JoinStorage = {
  getItem: (key) => localStorage.getItem(key),
  setItem: (key, value) => localStorage.setItem(key, value),
  removeItem: (key) => localStorage.removeItem(key),
};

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
  /** This identity came from a join whose store id is not compared yet; kept across restarts. */
  joining = $state(false);
  /** Why the wizard reopened: a restart lost the join it was waiting for. */
  joinNotice = $state<string | null>(null);
  /** A join this run knows of may still be granted. */
  #joinOpen = false;
  /** The one look at a join left over from before the restart. */
  #resume: Promise<IdentityState | null> | null = null;
  /** When the user made a recovery kit, from host settings. */
  kitMadeAt = $state<string | null>(null);

  gate = $derived.by<WelcomeGate>(() => {
    if (this.unavailable || this.state === null || this.state.state !== 'none') return 'none';
    if (this.status === 'dismissed') return 'finish';
    if (!library.loaded) return 'none';
    return library.games.length === 0 ? 'wizard' : 'prompt';
  });

  async load(): Promise<void> {
    this.loading = true;
    try {
      const read = await api.userIdentity();
      const first = this.#resume === null;
      this.#resume ??= this.#resumeJoin(read);
      const resumed = await this.#resume;
      this.#apply((first && resumed) || read);
      void this.#readKitDate();
    } catch (caught) {
      const failed = this.#failed(caught);
      if (!this.unavailable) this.error = failed;
    } finally {
      this.loading = false;
    }
  }

  async #resumeJoin(read: IdentityState): Promise<IdentityState | null> {
    if (read.state !== 'none') return null;
    const result = await resumeJoin(api, joinStorage, Date.now());
    if (result.kind === 'ready') return result.state;
    if (result.kind === 'lost') {
      this.#joinOpen = true;
      this.joinNotice = JOIN_LOST_TEXT;
      this.open('join');
    }
    return null;
  }

  #apply(state: IdentityState): void {
    this.state = state;
    if (state.state !== 'ready') {
      this.joining = false;
    } else if (this.#joinOpen || pendingJoin(joinStorage)) {
      joinArrived(joinStorage, state.userId);
      this.#joinOpen = false;
      this.joining = true;
    } else {
      this.joining ||= isSettling(joinStorage, state.userId);
    }
  }

  async #readKitDate(): Promise<void> {
    try {
      const made = (await api.hostSettings())[KIT_MADE_KEY];
      this.kitMadeAt = typeof made === 'string' ? made : null;
    } catch {
      // No date to show; the kit step still works.
    }
  }

  /** The join is settled (adopted, migrated or postponed): nothing is waiting to be compared. */
  joinSettled(): void {
    this.joining = false;
    clearSettling(joinStorage);
  }

  /** A state the engine answered with directly (`completeJoin`). */
  changed(state: IdentityState): void {
    this.#apply(state);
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
    this.startAt = path ?? this.startAt;
    this.wizardOpen = true;
  }

  /** Closing before an identity exists leaves it pending; afterwards the wizard is finished. */
  close(): void {
    this.wizardOpen = false;
    this.startAt = null;
    this.joinNotice = null;
    this.#setStatus(this.state?.state === 'ready' ? 'done' : 'dismissed');
  }

  finish(): void {
    this.#setStatus('done');
  }

  /** "I'm new": the identity, the name, and the store id (an existing Steam identity keeps its id). */
  async createNew(name: string): Promise<EngineError | null> {
    this.#abandonJoin();
    return this.#guard(async () => {
      // A retry after a later step failed finds the identity already made: resume, don't recreate.
      const made = this.state?.state === 'ready' ? this.state : await api.createIdentity();
      if (made.state !== 'ready') return;
      this.state = made;
      await api.setProfileName(name.trim());
      await claimStoreId(api, made.userId);
    });
  }

  async restore(kit: string, passphrase: string): Promise<EngineError | null> {
    this.#abandonJoin();
    return this.#guard(async () => {
      this.state = await api.restoreIdentity(kit, passphrase);
    });
  }

  /** A join request: its code is shown by the caller. */
  async beginJoin(): Promise<{ request: JoinRequest | null; error: EngineError | null }> {
    let request: JoinRequest | null = null;
    this.arrived = [];
    this.joining = false;
    this.joinNotice = null;
    this.#joinOpen = true;
    const error = await this.#guard(async () => {
      const made = await api.beginJoin();
      rememberJoin(joinStorage, made);
      request = made;
    });
    return { request, error };
  }

  /** Withdraws our own request; nothing to report if it is already gone. */
  async cancelJoin(requestId: string): Promise<void> {
    this.#abandonJoin();
    await api.cancelJoin(requestId).catch(() => undefined);
  }

  /** Our request ran out without a grant. */
  joinExpired(): void {
    this.#abandonJoin();
  }

  #abandonJoin(): void {
    this.#joinOpen = false;
    forgetJoin(joinStorage);
  }

  /** The kit text for a passphrase, or why not. */
  async makeKit(passphrase: string): Promise<{ text: string | null; error: EngineError | null }> {
    let text: string | null = null;
    const error = await this.#guard(async () => {
      text = (await api.exportRecoveryKit(passphrase)).text;
    });
    if (!error) await this.#recordKit();
    return { text, error };
  }

  /** Saving the date never fails the kit. */
  async #recordKit(): Promise<void> {
    const madeAt = new Date().toISOString();
    try {
      await api.setHostSettings({ [KIT_MADE_KEY]: madeAt });
      this.kitMadeAt = madeAt;
    } catch {
      // The kit is made; only the "made on" line is missing.
    }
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
