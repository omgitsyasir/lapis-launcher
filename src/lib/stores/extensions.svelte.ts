import { api, toEngineError } from '../api';
import { describeInstallError } from '../install-errors';
import type { BundledReport, EngineError, ExtensionsOverview, InstalledExtension } from '../types';
import { activity } from './activity.svelte';

class ExtensionsStore {
  overview = $state<ExtensionsOverview>({ extensions: [], errors: [] });
  busy = $state(false);
  error = $state<EngineError | null>(null);
  /** What installing the bundled zips did on open; `null` before the engine reports. */
  bundled = $state<BundledReport | null>(null);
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

  /** Anything without a problem may be enabled. */
  canEnable(extension: InstalledExtension): boolean {
    return extension.problem === null;
  }

  #report(caught: unknown): void {
    this.error = toEngineError(caught);
    activity.add('error', 'extensions', describeInstallError(this.error));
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
  uninstall = (id: string) => this.#act(() => api.uninstallExtension(id));
}

export const extensions = new ExtensionsStore();
