# StorageApi

What Lapis keeps on this device, by kind of data, for Settings > Data & storage. Source: `src/lib/storage-types.ts`; live: `adapter/tauri.ts`; mock: `adapter/mock-storage.ts` (totals and bar segments in `src/lib/storage-logic.ts`; state in `stores/storage.svelte.ts`).

Categories: `games`, `snapshots`, `transfers`, `extensions`, `media`, `library`. Each reports `{ bytes, items }`, and the result carries `measuredAt`.

The live adapter refuses both methods with `lapis.needsCore` until core reports sizes (request filed in `requests/core.md`). The page then shows "Size unknown", keeps the navigation actions and hides the clear actions.

### `storageUsage`

- **Since**: `0.4.0`
- **Signature**: `storageUsage(refresh?: boolean): Promise<StorageUsage>`
- **Params**: `refresh`: measure again instead of answering from the last measurement.
- **Result**: `{ categories: Record<StorageCategory, { bytes, items }>, measuredAt }`.
- **Errors**: Live: `lapis.needsCore` ("Needs Lapis core beta.10 or newer.").
- **Events**: None.
- **Live**: No command yet; rejects with `lapis.needsCore`.
- **Mock**: Games and snapshots come from the mock library (installed games' sizes, saved snapshots at 12 MB each); the other categories are fixed. `refresh` makes no difference.
- **Notes**: The page loads it when opened and again from the Refresh button.

### `clearStorage`

- **Since**: `0.4.0`
- **Signature**: `clearStorage(category: 'media' | 'transfers'): Promise<StorageUsage>`
- **Params**: `category`: `media` empties the image and web cache; `transfers` removes the files of finished P2P transfers.
- **Result**: The usage after clearing.
- **Errors**: Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: No command yet; rejects with `lapis.needsCore`.
- **Mock**: Zeroes the category in memory until reload; nothing else changes.
- **Notes**: The page asks for confirmation before calling it. Other categories are never cleared from here.
