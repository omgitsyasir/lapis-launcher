// Data & storage: how much space Lapis uses on this device, by kind of data.

export type StorageCategory = 'games' | 'snapshots' | 'transfers' | 'extensions' | 'media' | 'library';

export interface StorageEntry {
  bytes: number;
  items: number;
}

export interface StorageUsage {
  categories: Record<StorageCategory, StorageEntry>;
  /** ISO time the sizes were measured. */
  measuredAt: string;
}

export interface StorageApi {
  /** Sizes per category; `refresh` measures again instead of answering from the last measurement. */
  storageUsage(refresh?: boolean): Promise<StorageUsage>;
  /** Empties one clearable category and resolves to the new usage. */
  clearStorage(category: 'media' | 'transfers'): Promise<StorageUsage>;
}
