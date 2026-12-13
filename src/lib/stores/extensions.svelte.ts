import { api, toEngineError } from '../api';
import type { EngineError, ExtensionsOverview, InstalledExtension } from '../types';
import { activity } from './activity.svelte';

class ExtensionsStore {
  overview = $state<ExtensionsOverview>({ extensions: [], errors: [], publishers: [] });
  busy = $state(false);
  error = $state<EngineError | null>(null);
  #turn = 0;

  async read(): Promise<void> {
    const turn = ++this.#turn;
    const overview = await api.listExtensions();
    if (this.#turn === turn) this.overview = overview;
  }

  async reread(): Promise<void> {
    try {
      await this.read();
    } catch (error) {
      this.#report(error);
    }
  }

  /** Only an approved build (or one that carries just data) may be enabled. */
  canEnable(extension: InstalledExtension): boolean {
    return extension.approval === 'approved' || extension.approval === 'notRequired';
  }

  /** Whether the package's publisher is on the trusted list. */
  isTrusted(key: string | null): boolean {
    return key !== null && this.overview.publishers.some((item) => item.key === key);
  }

  #report(caught: unknown): void {
    this.error = toEngineError(caught);
    activity.add('error', 'extensions', `${this.error.message} (${this.error.code})`);
  }

  async #act(work: () => Promise<void>): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    this.error = null;
    try {
      await work();
      return true;
    } catch (error) {
      this.#report(error);
      return false;
    } finally {
      // A refused change can still alter the recorded errors, with no event.
      await this.reread();
      this.busy = false;
    }
  }

  rescan = () => this.#act(() => api.reloadExtensions());
  setEnabled = (id: string, enabled: boolean) =>
    this.#act(() => api.setExtensionEnabled(id, enabled));
  approve = (id: string, version: string) => this.#act(() => api.approveExtension(id, version));
  revoke = (id: string, version: string) =>
    this.#act(async () => {
      await api.revokeExtensionApproval(id, version);
      // The engine leaves it enabled though it can no longer run.
      await api.setExtensionEnabled(id, false);
    });
  trust = (key: string, name: string) => this.#act(() => api.trustPublisher(key, name));
  untrust = (key: string) => this.#act(() => api.untrustPublisher(key));
}

export const extensions = new ExtensionsStore();
