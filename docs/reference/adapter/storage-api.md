# StorageApi

What Lapis keeps on this device, by kind of data, for Settings > Data & storage. Source: `src/lib/storage-types.ts`; live: `adapter/tauri-storage.ts`; mock: `adapter/mock-storage.ts` (totals and bar segments in `src/lib/storage-logic.ts`; state in `stores/storage.svelte.ts`).

Categories: `games`, `snapshots`, `transfers`, `extensions`, `media`, `library`. Each reports `{ bytes, items }`, and the result carries `measuredAt`.

Three categories have a clean-up action: `media` (Clear cache), `snapshots` (Clean up: "Removes snapshot data no save needs any more. Anything from the last 24 hours is kept.") and `transfers` (Clear finished). The page asks for confirmation first. The store refreshes on the `storageUsageChanged` event.

### `storageUsage`

- **Since**: `0.4.0`
- **Signature**: `storageUsage(refresh?: boolean): Promise<StorageUsage>`
- **Params**: `refresh`: measure again instead of answering from the last measurement.
- **Result**: `{ categories: Record<StorageCategory, { bytes, items }>, measuredAt }`.
- **Errors**: None.
- **Events**: `storageUsageChanged` after each finished walk.
- **Live**: [`storage_usage`](../commands/storage.md#storage_usage) with `{ refresh }`
- **Mock**: Games and snapshots come from the mock library (installed games' sizes, saved snapshots at 12 MB each); the other categories are fixed. `refresh` makes no difference.
- **Notes**: The page loads it when opened and again from the Refresh button.

### `clearStorage`

- **Since**: `0.4.0`
- **Signature**: `clearStorage(category: 'media' | 'snapshots' | 'transfers'): Promise<StorageUsage>`
- **Params**: `category`: `media` empties the image and web cache; `snapshots` removes snapshot data no save needs any more (the last 24 hours are kept); `transfers` removes the finished P2P transfers.
- **Result**: The usage after clearing: the clean-up runs, then `storage_usage(false)` is read again.
- **Errors**: None.
- **Events**: `storageUsageChanged` (the new walk); `transferRemoved` for `transfers`.
- **Live**: [`clear_media_cache`](../commands/storage.md#clear_media_cache), [`prune_snapshots`](../commands/storage.md#prune_snapshots) or [`remove_finished_transfers`](../commands/storage.md#remove_finished_transfers), then `storage_usage`.
- **Mock**: Zeroes `media` and `transfers`, and trims each snapshot's unused part (`snapshots`), in memory until reload; nothing else changes.
- **Notes**: The page asks for confirmation before calling it. Other categories are never cleared from here.
