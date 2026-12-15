import { api, toEngineError } from '../api';
import type { ExtensionUpdate, InstallSource } from '../extension-types';
import { describeInstallError } from '../install-errors';
import type { EngineError, InstalledExtension } from '../types';
import { activity } from './activity.svelte';
import { extensions } from './extensions.svelte';

class ExtensionInstallStore {
  /** Work in flight by key, so the rest of the view stays usable and a source starts once. */
  pending = $state<Record<string, true>>({});
  updates = $state<Record<string, ExtensionUpdate>>({});
  error = $state<EngineError | null>(null);
  checking = $state(false);
  /** A fresh install waiting for the person to say whether to turn it on. */
  consent = $state<InstalledExtension | null>(null);

  isPending = (key: string): boolean => this.pending[key] === true;
  repoKey = (source: InstallSource): string =>
    `repo:${source.repo.trim()}|${source.tag?.trim() ?? ''}|${source.tagPrefix?.trim() ?? ''}`;
  updateKey = (id: string): string => `update:${id}`;
  readonly fileKey = 'file';
  readonly folderKey = 'folder';

  #fail(caught: unknown): void {
    this.error = toEngineError(caught);
    activity.add('error', 'extensions', describeInstallError(this.error));
  }

  async #run<T>(key: string, work: () => Promise<T>): Promise<T | null> {
    if (this.pending[key]) return null;
    this.pending[key] = true;
    this.error = null;
    try {
      return await work();
    } catch (caught) {
      this.#fail(caught);
      return null;
    } finally {
      delete this.pending[key];
    }
  }

  /** A fresh install is asked about once; one that replaced an enabled extension is not. */
  async #landed(installed: InstalledExtension): Promise<void> {
    const wasEnabled = extensions.overview.extensions.some((e) => e.id === installed.id && e.enabled);
    activity.add('info', 'extensions', `Installed ${installed.displayName} ${installed.version}.`);
    await extensions.reread();
    if (!wasEnabled && !installed.enabled) this.consent = installed;
  }

  async install(source: InstallSource): Promise<boolean> {
    const installed = await this.#run(this.repoKey(source), () => api.installExtension(source));
    if (installed) await this.#landed(installed);
    return installed !== null;
  }

  async installFile(): Promise<void> {
    const installed = await this.#run(this.fileKey, async () => {
      const path = await api.pickExtensionZip();
      return path ? api.installExtensionFile(path) : null;
    });
    if (installed) await this.#landed(installed);
  }

  async installFolder(): Promise<void> {
    const installed = await this.#run(this.folderKey, async () => {
      const path = await api.pickExtensionFolder();
      return path ? api.installExtensionFolder(path) : null;
    });
    if (installed) await this.#landed(installed);
  }

  /** Turns the extension that was just installed on. */
  async confirmConsent(): Promise<void> {
    const target = this.consent;
    this.consent = null;
    if (target) await extensions.setEnabled(target.id, true);
  }

  /** It stays installed and off; the card's switch turns it on later. */
  declineConsent(): void {
    const target = this.consent;
    this.consent = null;
    if (target) activity.add('info', 'extensions', `${target.displayName} is installed and off.`);
  }

  async checkUpdates(): Promise<void> {
    if (this.checking) return;
    this.checking = true;
    this.error = null;
    try {
      const found = await api.checkExtensionUpdates();
      this.updates = Object.fromEntries(found.map((item) => [item.extensionId, item]));
      for (const item of found) {
        if (item.error) activity.add('warn', 'extensions', `${item.extensionId}: ${describeInstallError(item.error)}`);
      }
    } catch (caught) {
      this.#fail(caught);
    } finally {
      this.checking = false;
    }
  }

  /** Updates keep the enabled choice and never ask. */
  async update(id: string): Promise<void> {
    const installed = await this.#run(this.updateKey(id), () => api.updateExtension(id));
    if (installed === null) return;
    delete this.updates[id];
    activity.add('info', 'extensions', `Updated ${installed.displayName} to ${installed.version}.`);
    await extensions.reread();
  }
}

export const extensionInstalls = new ExtensionInstallStore();
