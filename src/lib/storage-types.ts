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

/** The categories with a clean-up action: `snapshots` removes snapshot data no save needs any
 *  more (the last 24 hours are kept), `transfers` removes finished transfers. */
export type ClearableStorage = 'media' | 'snapshots' | 'transfers';

export interface StorageApi {
  /** Sizes per category; `refresh` measures again instead of answering from the last measurement. */
  storageUsage(refresh?: boolean): Promise<StorageUsage>;
  /** Cleans up one category, then reads the sizes again and resolves to them. */
  clearStorage(category: ClearableStorage): Promise<StorageUsage>;
}
