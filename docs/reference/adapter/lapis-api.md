# LapisApi (core members)

Members declared directly on `LapisApi` in `src/lib/types.ts`; the other members come from the interfaces listed in `README.md`. Live: `src/lib/adapter/tauri.ts`. Mock: `src/lib/adapter/mock.ts` (state in memory; every call except `assetUrl` waits for the library to load via `afterLoad`). Mock events are delivered one macrotask (`setTimeout 0`) after the call, to `subscribe` handlers.

### `status`

- **Since**: `0.3.0`
- **Signature**: `status(): Promise<EngineStatus>`
- **Params**: none
- **Result**: `EngineStatus` (`connected`, `error`, `report`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: never rejects.
- **Events**: None.
- **Live**: [`get_engine_status`](../commands/mod.md#get_engine_status) with no args
- **Mock**: Always `{connected: true, error: null, report: null}`.
- **Notes**: The only place a startup report (interrupted or committed transfers, launches, extension errors) is delivered.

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
- **Params**: `request`: `LaunchRequest` (`gameId` and the action to run).
- **Result**: `LaunchResult` (`sessionId`, `pid`, `notices`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notInstalled, overlay.protectedTitle. Mock: `game.notFound`; `game.notInstalled` when `capabilities.canPlay` is false; `overlay.protectedTitle` for a bound protected fixture.
- **Events**: Live: `gameStarted`, `gameStateChanged`, later `gameExited`. Mock: `gameStateChanged` (Running), then `gameStarted`.
- **Live**: [`launch_game`](../commands/library.md#launch_game) with `{ request }`
- **Mock**: Moves the game to `Running` in memory, applies the bound emulator's overlay layer, and schedules an `achievementUnlocked` event after 3 s. Result has `sessionId: null`, `pid: null`.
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
- **Result**: One game's entries, newest first.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`save_history`](../commands/saves.md#save_history) with `{ gameId, limit }`
- **Mock**: Filters the in-memory history.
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
- **Result**: The engine registry: capabilities of enabled, approved extensions by kind.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None (the window re-reads on `extensionsChanged`).
- **Live**: [`extension_registry`](../commands/extensions.md#extension_registry) with no args
- **Mock**: Derived from the current mock extensions on every call (`mockRegistry`), so toggling an extension changes it. Only enabled extensions whose approval is `approved`/`notRequired` count.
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
- **Result**: Installed extensions, load errors and trusted publishers.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`list_extensions`](../commands/extensions.md#list_extensions) with no args
- **Mock**: A clone of the overview: blank in `empty` mode, else `mockExtensions()` plus the mock P2P extension.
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
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notUsable. Mock: `extension.notFound`; `extension.notUsable` when enabling a version whose approval is not `approved` or `notRequired`.
- **Events**: Mock: `extensionsChanged`; also drives the mock P2P state (see p2p-api.md).
- **Live**: [`set_extension_enabled`](../commands/extensions.md#set_extension_enabled) with `{ id, enabled }`
- **Mock**: Flips `enabled` in memory.
- **Notes**: None.

### `approveExtension`

- **Since**: `0.3.0`
- **Signature**: `approveExtension(id: string, version: string): Promise<void>`
- **Params**: `id`; `version`.
- **Result**: Resolves when approved.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.notUsable. Mock: `extension.notFound`; `extension.notUsable` when approval is `refused`.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`approve_extension`](../commands/extensions.md#approve_extension) with `{ id, version }`
- **Mock**: Ignores `version`; sets approval `approved`.
- **Notes**: None.

### `revokeExtensionApproval`

- **Since**: `0.3.0`
- **Signature**: `revokeExtensionApproval(id: string, version: string): Promise<void>`
- **Params**: `id`; `version`.
- **Result**: Resolves when revoked.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `extension.notFound`.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`revoke_extension_approval`](../commands/extensions.md#revoke_extension_approval) with `{ id, version }`
- **Mock**: Ignores `version`; `approved` becomes `needed`; `enabled` is left alone, as in the engine.
- **Notes**: None.

### `trustPublisher`

- **Since**: `0.3.0`
- **Signature**: `trustPublisher(key: string, name: string): Promise<void>`
- **Params**: `key`: base64 ed25519 public key; `name`.
- **Result**: Resolves when trusted.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: extension.invalidPublisherKey. Mock: `extension.invalidPublisherKey` for a non-base64 key.
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`trust_publisher`](../commands/extensions.md#trust_publisher) with `{ key, name }`
- **Mock**: Upserts the publisher; that publisher's `refused` extensions become `needed`.
- **Notes**: None.

### `untrustPublisher`

- **Since**: `0.3.0`
- **Signature**: `untrustPublisher(key: string): Promise<void>`
- **Params**: `key`.
- **Result**: Resolves when removed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: Mock: `extensionsChanged`.
- **Live**: [`untrust_publisher`](../commands/extensions.md#untrust_publisher) with `{ key }`
- **Mock**: Removes the publisher; its executable extensions become `refused` and disabled.
- **Notes**: None.

### `playtimeDays`

- **Since**: `0.3.0`
- **Signature**: `playtimeDays(): Promise<PlaytimeDay[] | null>`
- **Params**: none
- **Result**: Daily playtime for the past year on this device, or `null` when it could not be read.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`); the library store turns that into `null`.
- **Events**: None.
- **Live**: [`playtime_days`](../commands/playtime.md#playtime_days) over the past 365 local days, aggregated per date by `playtimeByDay` (`src/lib/playtime-map.ts`).
- **Mock**: `[]` in `empty` mode, else `mockPlaytime().days`.
- **Notes**: Callers must treat `null` as no data.

### `subscribe`

- **Since**: `0.3.0`
- **Signature**: `subscribe(handler: (event: EngineEvent) => void): Promise<() => void>`
- **Params**: `handler`: receives each `EngineEvent`.
- **Result**: An unsubscribe function.
- **Errors**: Does not reject in practice.
- **Events**: Subscribes to every `EngineEvent` (union in `src/lib/types.ts`).
- **Live**: No command; `listen('engine-event')` from `@tauri-apps/api/event`, passing the payload to `handler`.
- **Mock**: Handlers live in a `Set`; events are cloned and delivered one macrotask after the call that caused them.
- **Notes**: The mock emits only a subset of the events the live engine can send.
