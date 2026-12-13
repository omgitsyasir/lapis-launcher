import { api, toEngineError } from '../api';
import type { CatalogEntry, ExtensionUpdate, InstallSource } from '../extension-types';
import { describeInstallError } from '../install-errors';
import type { EngineError, InstalledExtension } from '../types';
import { activity } from './activity.svelte';
import { extensions } from './extensions.svelte';

/** What the trust dialog shows. Opening it trusts nobody. */
export interface TrustPromptState {
  extension: InstalledExtension;
  /** Prefilled for catalog installs; otherwise the person types it. */
  suggestedName: string;
  fingerprint: string | null;
}

const GITHUB_SHAPE = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\/[A-Za-z0-9._-]{1,100}$/;

/** Whether `text` looks like `owner/repo`. */
export const isRepoShape = (text: string): boolean => GITHUB_SHAPE.test(text.trim());

class ExtensionInstallStore {
  /** Work in flight by key, so the rest of the view stays usable and a source starts once. */
  pending = $state<Record<string, true>>({});
  updates = $state<Record<string, ExtensionUpdate>>({});
  trustPrompt = $state<TrustPromptState | null>(null);
  error = $state<EngineError | null>(null);
  checking = $state(false);

  isPending = (key: string): boolean => this.pending[key] === true;
  catalogKey = (entry: CatalogEntry): string => `catalog:${entry.id}`;
  repoKey = (source: InstallSource): string =>
    `repo:${source.repo.trim()}|${source.tag?.trim() ?? ''}|${source.tagPrefix?.trim() ?? ''}`;
  updateKey = (id: string): string => `update:${id}`;
  readonly fileKey = 'file';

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

  async #landed(installed: InstalledExtension, suggestedName: string): Promise<void> {
    activity.add('info', 'extensions', `Installed ${installed.displayName} ${installed.version}; it is disabled.`);
    await extensions.reread();
    if (installed.publisherKey !== null && !extensions.isTrusted(installed.publisherKey)) {
      await this.openTrust(installed, suggestedName);
    }
  }

  /** Shows the publisher's key and fingerprint; trusting is a separate click inside it. */
  async openTrust(extension: InstalledExtension, suggestedName = ''): Promise<void> {
    if (extension.publisherKey === null) return;
    let fingerprint: string | null = null;
    try {
      fingerprint = await api.publisherFingerprint(extension.publisherKey);
    } catch {
      fingerprint = null;
    }
    this.trustPrompt = { extension, suggestedName, fingerprint };
  }

  closeTrust = (): void => {
    this.trustPrompt = null;
  };

  async installCatalog(entry: CatalogEntry): Promise<void> {
    const installed = await this.#run(this.catalogKey(entry), () =>
      api.installExtension({ repo: entry.repo, tagPrefix: entry.tagPrefix }),
    );
    if (installed) await this.#landed(installed, entry.publisherName);
  }

  async install(source: InstallSource): Promise<boolean> {
    const installed = await this.#run(this.repoKey(source), () => api.installExtension(source));
    if (installed) await this.#landed(installed, '');
    return installed !== null;
  }

  async installFile(): Promise<void> {
    const installed = await this.#run(this.fileKey, async () => {
      const path = await api.pickExtensionZip();
      return path ? api.installExtensionFile(path) : null;
    });
    if (installed) await this.#landed(installed, '');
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

  async update(id: string): Promise<void> {
    const installed = await this.#run(this.updateKey(id), () => api.updateExtension(id));
    if (installed === null) return;
    delete this.updates[id];
    await this.#landed(installed, '');
  }
}

export const extensionInstalls = new ExtensionInstallStore();
