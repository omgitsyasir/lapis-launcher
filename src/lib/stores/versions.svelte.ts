import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import type { ActiveChoice } from '../dlc-logic';
import { choiceValue } from '../dlc-logic';
import { checkErrorText, PRE_UPDATE_REASON, snapshotToast } from '../version-logic';
import type { InstalledVersionInput } from '../version-types';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';

export interface CheckError {
  kind: 'unsupported' | 'error';
  text: string;
}

/** Installed versions, update checks, the pre-update backup and DLC switches. */
class VersionsStore {
  checking = new SvelteMap<string, boolean>();
  busy = new SvelteMap<string, boolean>();
  checkError = new SvelteMap<string, CheckError>();
  /** Whether a provider can update the game (always false in the Tauri build). */
  updater = new SvelteMap<string, boolean>();

  async loadUpdater(gameId: string): Promise<void> {
    this.updater.set(gameId, await api.updateProvider(gameId).catch(() => false));
  }

  async check(gameId: string): Promise<void> {
    this.checking.set(gameId, true);
    this.checkError.delete(gameId);
    try {
      await api.checkLatestVersion(gameId);
    } catch (caught) {
      this.checkError.set(gameId, checkErrorText(toEngineError(caught)));
    } finally {
      this.checking.delete(gameId);
      void library.refresh(gameId);
    }
  }

  /** `null` forgets the installed version; `true` when the engine took it. */
  async setInstalled(gameId: string, input: InstalledVersionInput | null): Promise<boolean> {
    return this.#work(gameId, async () => {
      await api.setInstalledVersion(gameId, $state.snapshot(input));
      toasts.push(input ? 'Installed version saved' : 'Installed version cleared');
    });
  }

  /** Pins the saves before an update; `true` when it worked. */
  async backup(gameId: string): Promise<boolean> {
    return this.#work(gameId, async () => {
      toasts.push(snapshotToast(await api.snapshotBeforeUpdate(gameId, PRE_UPDATE_REASON)));
    });
  }

  /** Backs the saves up first and stops there if that fails. */
  async update(gameId: string): Promise<void> {
    if (!(await this.backup(gameId))) return;
    await this.#work(gameId, async () => {
      await api.updateGame(gameId);
      toasts.push(`Updated ${library.title(gameId)}`);
    });
    this.checkError.delete(gameId);
  }

  async setDlcActive(gameId: string, dlcId: string, choice: ActiveChoice): Promise<void> {
    await this.#work(gameId, async () => {
      await api.setDlcActive(gameId, dlcId, choiceValue(choice));
    });
  }

  async #work(gameId: string, work: () => Promise<void>): Promise<boolean> {
    this.busy.set(gameId, true);
    try {
      await work();
      return true;
    } catch (caught) {
      toasts.push(toEngineError(caught).message, 'error');
      return false;
    } finally {
      this.busy.delete(gameId);
      void library.refresh(gameId);
    }
  }
}

export const versions = new VersionsStore();
