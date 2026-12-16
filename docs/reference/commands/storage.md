# storage commands

Data & storage: sizes and the three clean-up actions. Thin wrappers on the engine in `src-tauri/src/commands/storage.rs` (core `0.1.0-beta.10`, pinned at rev `78b8dd6`). Errors are `EngineError { code, message, data? }`; `EngineState::engine()` fails with the engine's startup error if the engine did not open. The Settings page Data & storage uses them (`StoragePanel`, `stores/storage.svelte.ts`); the adapter is `adapter/tauri-storage.ts`.

### `storage_usage`

- **Since**: `0.4.0`
- **Params**: `refresh`: `bool`; `true` walks the disk again, `false` answers from the last walk when there is one
- **Result**: `StorageUsage` (`{ measuredAt, categories: { games, snapshots, transfers, extensions, media, library } }`, each `{ bytes, items }`)
- **Errors**: none
- **Events**: `storageUsageChanged` after every finished walk
- **Example**: `storageUsage(refresh?` -> `invoke('storage_usage', { refresh })`
- **Notes**: One walk runs at a time; a caller that arrives during a walk gets its result.

### `clear_media_cache`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `u64`, the bytes freed
- **Errors**: none
- **Events**: none
- **Example**: `clearStorage('media')` -> `invoke('clear_media_cache')`
- **Notes**: Removes only orphaned media; a file a game record still names stays. The next `storage_usage(false)` walks again.

### `prune_snapshots`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `u64`, the bytes freed
- **Errors**: none
- **Events**: none
- **Example**: `clearStorage('snapshots')` -> `invoke('prune_snapshots')`
- **Notes**: Runs the blob retention now: data no save history, device head or live config profile names goes once it is 24 hours old, so anything from the last 24 hours is kept. The history itself is never cut.

### `remove_finished_transfers`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `u32`, how many transfers were removed
- **Errors**: none
- **Events**: `transferRemoved` for each
- **Example**: `clearStorage('transfers')` -> `invoke('remove_finished_transfers')`
- **Notes**: Completed, failed and cancelled transfers; queued, running, paused and interrupted ones stay.
