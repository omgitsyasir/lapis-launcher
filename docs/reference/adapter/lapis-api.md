# LapisApi (core members)

Members declared directly on `LapisApi` in `src/lib/types.ts`; the other members come from the interfaces listed in `README.md`. Live: `src/lib/adapter/tauri.ts`. Mock: `src/lib/adapter/mock.ts` (state in memory; every call except `assetUrl` waits for the library to load via `afterLoad`). Mock events are delivered one macrotask (`setTimeout 0`) after the call, to `subscribe` handlers.

### `status`

- **Since**: `0.3.0`
- **Signature**: `status(): Promise<EngineStatus>`
- **Params**: none
- **Result**: `EngineStatus` (`connected`, `error`, `report`, `notices`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: never rejects.
- **Events**: None.
- **Live**: [`get_engine_status`](../commands/mod.md#get_engine_status) with no args
- **Mock**: `{connected: true, error: null, report, notices: []}`; `report` is a sample (`mockStartupReport`) with `bundled: {installed: [], updated: ['lapis-hud'], failed: [{file: 'lapis-remote-store.zip', ...}]}`, and `null` in `empty` mode.
- **Notes**: The only place a startup report (interrupted or committed transfers, launches, extension errors, and `bundled`: the official extensions installed, updated or failed on open) is delivered. The failures show in the Extensions view and the activity drawer. `notices` (since `0.4.0`) are startup messages from the launcher itself; `engine-events.ts` adds each to the activity list as a warning.

### `listGames`

- **Since**: `0.3.0`
- **Signature**: `listGames(): Promise<GameEntity[]>`
- **Params**: none
- **Result**: All library games.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`list_games`](../commands/library.md#list_games) with no args; each game: result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: In-memory games seeded by `loadLibrary(mode)` (`empty`, `sample` or `auto`), each passed through `withEffective` (fills `user` and `effective`).
- **Notes**: Mock mode comes from the `?mock=empty|sample` URL parameter (see README).

### `getGame`

- **Since**: `0.3.0`
- **Signature**: `getGame(id: string): Promise<GameEntity | null>`
- **Params**: `id`: game id (not the canonical id).
- **Result**: The game, or `null` if unknown.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`get_game`](../commands/library.md#get_game) with `{ id }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Lookup in memory; `null` when missing, never rejects.
- **Notes**: None.

### `gameDetails`

- **Since**: `0.3.0`
- **Signature**: `gameDetails(canonicalId: string): Promise<GameDetails | null>`
- **Params**: `canonicalId`: store id such as `steam:1740300`.
- **Result**: Store data the engine does not carry, or `null` when there is none.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`game_details`](../commands/details.md#game_details) with `{ canonicalId }`; asset paths in the result are mapped to URLs with `mapAssets`
- **Mock**: Cloned fixture details from the library loader, or `null`.
- **Notes**: None.

### `assetUrl`

- **Since**: `0.3.0`
- **Signature**: `assetUrl(path: string): string`
- **Params**: `path`: absolute file path or asset path.
- **Result**: A URL the window can load. Synchronous.
- **Errors**: Cannot reject.
- **Events**: None.
- **Live**: No command, client-side: `convertFileSrc(path)` from `@tauri-apps/api/core`.
- **Mock**: `dumpUrl(path)` from `src/lib/mock/library.ts`.
- **Notes**: Exempt from the mock's `afterLoad` delay. The only synchronous member.

### `launchGame`

- **Since**: `0.3.0`
- **Signature**: `launchGame(request: LaunchRequest): Promise<LaunchResult>`
- **Params**: `request`: `LaunchRequest` (`gameId`, the action to run, and optional `attributes`: opaque run key/values for services, such as `{ private: 'true' }` for "Play privately"; game detail's Play menu sends it through `library.launch(id, action, attributes)`, and a plain Play sends no `attributes`). The live command keeps only `private: "true"`; any other key, and `private: "false"`, is dropped before the engine sees it.
- **Result**: `LaunchResult` (`sessionId`, `pid`, `notices`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notInstalled, overlay.protectedTitle, `run.invalidAttribute` (`data.paths`). Mock: `game.notFound`; `game.notInstalled` when `capabilities.canPlay` is false; `overlay.protectedTitle` for a bound protected fixture.
- **Events**: Live: `gameStarted`, `gameStateChanged`, later `gameExited`. Mock: `gameStateChanged` (Running), then `gameStarted`.
- **Live**: [`launch_game`](../commands/library.md#launch_game) with `{ request }`
- **Mock**: Moves the game to `Running` in memory, applies the bound emulator's overlay layer, and schedules an `achievementUnlocked` event after 3 s. Result has `sessionId: null`, `pid: null`. Keeps the launch `attributes`; with `private: 'true'` the game's `stateDetail` reads "Playing privately: Discord shows nothing for this run." until it exits.
- **Notes**: The mock simulates exit only through `stopGame`.

### `stopGame`

- **Since**: `0.3.0`
- **Signature**: `stopGame(gameId: string): Promise<void>`
- **Params**: `gameId`.
- **Result**: Resolves when stopped.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notRunning. Mock: `game.notRunning` unless Running or Suspended.
- **Events**: Mock: `gameStateChanged` (Installed), `gameExited` with a 60 s summary.
- **Live**: [`stop_game`](../commands/library.md#stop_game) with `{ gameId }`
- **Mock**: Adds 60 s and one session to playtime for device `preview`, removes overlay layers, records a save snapshot.
- **Notes**: None.

### `listTransfers`

- **Since**: `0.3.0`
- **Signature**: `listTransfers(limit: number): Promise<TransferJob[]>`
- **Params**: `limit`: max jobs.
- **Result**: Jobs, newest first.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`list_transfers`](../commands/transfers.md#list_transfers) with `{ limit }`
- **Mock**: The first `limit` in-memory jobs.
- **Notes**: None.

### `pauseTransfer`

- **Since**: `0.3.0`
- **Signature**: `pauseTransfer(id: string): Promise<TransferJob>`
- **Params**: `id`: job id.
- **Result**: The updated job.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: transfer.invalidState. Mock: `transfer.notFound`; `transfer.invalidState` unless Queued or Running.
- **Events**: Mock: `transferChanged`.
- **Live**: [`pause_transfer`](../commands/transfers.md#pause_transfer) with `{ id }`
- **Mock**: State becomes `Paused`; speed cleared.
- **Notes**: None.

### `resumeTransfer`

- **Since**: `0.3.0`
- **Signature**: `resumeTransfer(id: string): Promise<TransferJob>`
- **Params**: `id`.
- **Result**: The updated job.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: transfer.invalidState. Mock: `transfer.notFound`; `transfer.invalidState` unless Paused, Interrupted, Cancelled or Failed.
- **Events**: Mock: `transferChanged`.
- **Live**: [`resume_transfer`](../commands/transfers.md#resume_transfer) with `{ id }`
- **Mock**: State becomes `Running` at a fixed 38 MB/s; no progress is simulated for seeded jobs.
- **Notes**: None.

### `cancelTransfer`

- **Since**: `0.3.0`
- **Signature**: `cancelTransfer(id: string): Promise<TransferJob>`
- **Params**: `id`.
- **Result**: The updated job.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: transfer.invalidState. Mock: `transfer.notFound`; `transfer.invalidState` unless Queued, Running, Paused, Interrupted or Failed.
- **Events**: Mock: `transferChanged`.
- **Live**: [`cancel_transfer`](../commands/transfers.md#cancel_transfer) with `{ id }`
- **Mock**: State becomes `Cancelled`.
- **Notes**: None.

### `discardTransfer`

- **Since**: `0.3.0`
- **Signature**: `discardTransfer(id: string): Promise<void>`
- **Params**: `id`.
- **Result**: Resolves when removed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `transfer.notFound`.
- **Events**: Mock: `transferRemoved`.
- **Live**: [`discard_transfer`](../commands/transfers.md#discard_transfer) with `{ id }`
- **Mock**: Removes the job from memory.
- **Notes**: None.

### `snapshotSaves`

- **Since**: `0.3.0`
- **Signature**: `snapshotSaves(request: LaunchRequest): Promise<SnapshotResult>`
- **Params**: `request`: the mock uses only `gameId`.
- **Result**: `SnapshotResult` (`fingerprint`, `change`, `skippedLinks`, `conflictCopy`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running. Mock: `game.notFound`; `game.running` while Running.
- **Events**: None.
- **Live**: [`snapshot_saves`](../commands/saves.md#snapshot_saves) with `{ request }`
- **Mock**: Prepends a 14.2 MB entry (note `Backed up by hand`) to the in-memory history; `change` is `firstSeen` for a game's first entry, else `unchanged`.
- **Notes**: None.

### `restoreSaves`

- **Since**: `0.3.0`
- **Signature**: `restoreSaves(request: LaunchRequest, saveId: string): Promise<RestoreResult>`
- **Params**: `request`; `saveId`: snapshot to restore.
- **Result**: `RestoreResult` (`diverged`, `preserved`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: saves.snapshotMissing, game.running. Mock: same codes.
- **Events**: None.
- **Live**: [`restore_saves`](../commands/saves.md#restore_saves) with `{ request, saveId }`
- **Mock**: Records a `Kept before restoring` entry, then re-adds the restored entry (note `restored`); `diverged` is always false.
- **Notes**: None.

### `saveHistory`

- **Since**: `0.3.0`
- **Signature**: `saveHistory(gameId: string, limit: number): Promise<SaveLineageEntry[]>`
- **Params**: `gameId`; `limit`.
- **Result**: One game's entries, newest first. A `note` of `newly covered` marks the first snapshot after the covered files grew (a baseline, not a change); the launcher shows it as "New files covered (baseline, not a change)". Each entry has `categories` (`('save' | 'config' | 'emulator')[]`, since core v0.1.0-beta.8; `[]` for older or remote entries). The Saves panel, the drawer's Saves tab and Saves & Profiles show them as pills; for `[]` they show the per-game coverage (the game's `configPaths` and emulator binding) with a muted "from current rules".
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`save_history`](../commands/saves.md#save_history) with `{ gameId, limit }`
- **Mock**: Filters the in-memory history. Fixtures cover `['save']`, `['save','config']`, `['save','emulator']` and `[]`; a recorded snapshot is `['save']` plus `'config'` when the game has a `snapshot: true` config path (emulator saves are not modelled).
- **Notes**: None.

### `listSaves`

- **Since**: `0.3.0`
- **Signature**: `listSaves(limitPerGame: number): Promise<SaveLineageEntry[]>`
- **Params**: `limitPerGame`.
- **Result**: Up to `limitPerGame` entries for every game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`list_saves`](../commands/saves.md#list_saves) with `{ limitPerGame }`
- **Mock**: Filters the in-memory history per game.
- **Notes**: None.

### `listRegistry`

- **Since**: `0.4.0`
- **Signature**: `listRegistry(): Promise<RegistryDto>`
- **Params**: none
- **Result**: The engine registry: capabilities of enabled extensions by kind.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None (the window re-reads on `extensionsChanged`).
- **Live**: [`extension_registry`](../commands/extensions.md#extension_registry) with no args
- **Mock**: Derived from the current mock extensions on every call (`mockRegistry`), so toggling an extension changes it. Only enabled extensions without a problem count.
- **Notes**: None.

### `enqueueTransfer`

- **Since**: `0.4.0`
- **Signature**: `enqueueTransfer(request: TransferRequestDto): Promise<EnqueueResult>`
- **Params**: `request`: the game, its source, driver key, kind and destination.
- **Result**: `{ job, alreadyActive }`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `transfer.unknownProvider` (no enabled acquisition extension has that driver key), `transfer.badDestination` (blank or relative destination).
- **Events**: `transferChanged`; `gameStateChanged` (to `Queued`) in the mock.
- **Live**: [`enqueue_transfer`](../commands/transfers.md#enqueue_transfer) with `{ request }`
- **Mock**: Pushes a `Queued` job (provider label from the extension name) and moves the game to `Queued`; the same game with an active job returns it with `alreadyActive: true`. Mock jobs do not progress.
- **Notes**: None.

### `listExtensions`

- **Since**: `0.3.0`
- **Signature**: `listExtensions(): Promise<ExtensionsOverview>`
- **Params**: none
- **Result**: Installed extensions, and load errors. Each extension has a `source` (`bundled`, `github`, `file` or `folder`) and `permissions`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`list_extensions`](../commands/extensions.md#list_extensions) with no args
- **Mock**: A clone of the overview: blank in `empty` mode, else `mockExtensions()` (three bundled, four added) plus the bundled mock P2P extension.
- **Notes**: None.

### `reloadExtensions`

- **Since**: `0.3.0`
- **Signature**: `reloadExtensions(): Promise<void>`
- **Params**: none
- **Result**: Resolves when reloaded.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`reload_extensions`](../commands/extensions.md#reload_extensions) with no args
- **Mock**: Only emits the event.
- **Notes**: None.

### `setExtensionEnabled`

- **Since**: `0.3.0`
- **Signature**: `setExtensionEnabled(id: string, enabled: boolean): Promise<void>`
- **Params**: `id`; `enabled`.
- **Result**: Resolves when set.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notUsable. Mock: `extension.notFound`; `extension.notUsable` when enabling an extension that has a `problem`.
- **Events**: Mock: `extensionsChanged`; also drives the mock P2P state (see p2p-api.md).
- **Live**: [`set_extension_enabled`](../commands/extensions.md#set_extension_enabled) with `{ id, enabled }`
- **Mock**: Flips `enabled` in memory.
- **Notes**: None.

### `playtimeDays`

- **Since**: `0.3.0`
- **Signature**: `playtimeDays(deviceId?: string): Promise<PlaytimeDay[] | null>`
- **Params**: `deviceId`: optional, counts only that device's sessions (the Stats device picker); absent is every device's synced sessions
- **Result**: Daily playtime for the past year, or `null` when it could not be read.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`); the library store turns that into `null`.
- **Events**: None.
- **Live**: [`playtime_days`](../commands/playtime.md#playtime_days) over the past 365 local days, aggregated per date by `playtimeByDay` (`src/lib/playtime-map.ts`); `deviceId` is passed on as the command's `device_id`.
- **Mock**: `[]` in `empty` mode, else `mockPlaytime(deviceId).days`; with a device, only the days that device owns (`dev-desktop` three days in five, `dev-deck` the rest, any other id none), so the devices add up to the whole.
- **Notes**: Callers must treat `null` as no data.

### `subscribe`

- **Since**: `0.3.0`
- **Signature**: `subscribe(handler: (event: EngineEvent) => void): Promise<() => void>`
- **Params**: `handler`: receives each `EngineEvent`.
- **Result**: An unsubscribe function.
- **Errors**: Does not reject in practice.
- **Events**: Subscribes to every `EngineEvent` (union in `src/lib/engine-event-types.ts`).
- **Live**: No command; `listen('engine-event')` from `@tauri-apps/api/event`, passing the payload to `handler`.
- **Mock**: Handlers live in a `Set`; events are cloned and delivered one macrotask after the call that caused them.
- **Notes**: The mock emits only a subset of the events the live engine can send.
