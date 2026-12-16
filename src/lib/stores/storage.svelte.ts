import { api, toEngineError } from '../api';
import type { ClearableStorage, StorageCategory, StorageUsage } from '../storage-types';
import type { EngineError } from '../types';

class StorageStore {
  usage = $state<StorageUsage | null>(null);
  loading = $state(false);
  /** Set while a clear runs. */
  clearing = $state<StorageCategory | null>(null);
  /** The engine could not report sizes because core is too old. */
  needsCore = $state(false);
  error = $state<EngineError | null>(null);

  async load(refresh = false): Promise<void> {
    this.loading = true;
    try {
      this.usage = await api.storageUsage(refresh);
      this.needsCore = false;
      this.error = null;
    } catch (error) {
      this.#fail(error);
    } finally {
      this.loading = false;
    }
  }

  async clear(category: ClearableStorage): Promise<void> {
    this.clearing = category;
    try {
      this.usage = await api.clearStorage(category);
      this.error = null;
    } catch (error) {
      this.error = toEngineError(error);
    } finally {
      this.clearing = null;
    }
  }

  /** A storage walk finished (`storageUsageChanged`): the sizes are fresher than ours. */
  measured(usage: StorageUsage): void {
    this.usage = usage;
    this.needsCore = false;
    this.error = null;
  }

  #fail(error: unknown): void {
    const failure = toEngineError(error);
    if (failure.code === 'lapis.needsCore') this.usage = null;
    this.needsCore = failure.code === 'lapis.needsCore';
    this.error = this.needsCore ? null : failure;
  }
}

export const storage = new StorageStore();
