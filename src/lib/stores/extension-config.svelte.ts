import { api, toEngineError } from '../api';
import { problemsByField, type ConfigProblems } from '../config-problems';
import type { ExtensionConfigDto } from '../extension-types';
import type { EngineError } from '../types';

const KEYCHAIN_UNAVAILABLE =
  'The system keychain is unavailable; the secret was not changed. Other settings were not saved either.';

interface Entry {
  config: ExtensionConfigDto | null;
  /** The read failed; not tried again until the next `clear`. */
  error: EngineError | null;
}

/** What the engine rejected in the last save of one extension. */
export interface SaveProblems extends ConfigProblems {
  /** An error that names no field (the extension is gone, or the engine failed). */
  form: string | null;
}

/** Each extension's settings: the schema its manifest declares and the config the engine keeps. */
class ExtensionConfigStore {
  #entries = $state<Record<string, Entry>>({});
  problems = $state<Record<string, SaveProblems>>({});
  saving = $state<Record<string, boolean>>({});

  /** Whether the extension has been read (a read that failed counts). */
  has(id: string): boolean {
    return id in this.#entries;
  }

  /** The config of the extension; `null` until read or when the read failed. */
  get(id: string): ExtensionConfigDto | null {
    return this.#entries[id]?.config ?? null;
  }

  /** The extension has settings. */
  hasSettings(id: string): boolean {
    return this.get(id)?.schema != null;
  }

  async load(id: string): Promise<void> {
    if (this.has(id)) return;
    await this.reload(id);
  }

  /** Reads again, whatever was kept. */
  async reload(id: string): Promise<void> {
    try {
      this.#entries[id] = { config: await api.extensionConfig(id), error: null };
    } catch (caught) {
      this.#entries[id] = { config: null, error: toEngineError(caught) };
    }
  }

  /** Only what someone has read is read again. */
  reloadIfKnown(id: string): void {
    if (this.has(id)) void this.reload(id);
  }

  /** Forgets everything read; forms read what they show again. */
  clear(): void {
    this.#entries = {};
    this.problems = {};
  }

  /** Sends the config. The engine's complaints end up in `problems[id]`. */
  async save(id: string, value: Record<string, unknown>): Promise<boolean> {
    this.saving[id] = true;
    try {
      this.#entries[id] = { config: await api.setExtensionConfig(id, value), error: null };
      delete this.problems[id];
      return true;
    } catch (caught) {
      this.problems[id] = this.#explain(toEngineError(caught));
      if (toEngineError(caught).code === 'extension.secretStoreUnavailable') await this.reload(id);
      return false;
    } finally {
      this.saving[id] = false;
    }
  }

  #explain(error: EngineError): SaveProblems {
    if (error.code === 'extension.secretStoreUnavailable') {
      return { fields: {}, other: [], form: KEYCHAIN_UNAVAILABLE };
    }
    if (error.code !== 'extension.invalidConfig') {
      return { fields: {}, other: [], form: error.message };
    }
    return { ...problemsByField(error.message), form: null };
  }
}

export const extensionConfig = new ExtensionConfigStore();
