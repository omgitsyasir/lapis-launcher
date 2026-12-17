# Events reference

The launcher has two Tauri event channels, both Rust to window. No other `emit(`/`listen(` channels exist in `src-tauri/src` or `src/lib` (searched). Every entry below reads **Since** `0.3.0`.

## Channels

### `engine-event`

- **Since**: `0.3.0`
- **Payload**: one `EngineEvent` (`src/lib/engine-event-types.ts`, re-exported by `types.ts`), serialised with a `type` tag. The Rust enum lives in the `lapis-engine` crate; the variants below are taken from the TS union.
- **Emitted by**: `src-tauri/src/engine.rs` subscribes to `engine.subscribe()` once the engine opens and passes events through `forward()` in `src-tauri/src/events.rs` to `app.emit(EVENT_NAME, event)`. `EVENT_NAME = "engine-event"`.
- **Consumed by**: `src/lib/adapter/tauri.ts` (`subscribe` = `listen<EngineEvent>('engine-event', e => handler(e.payload))`), applied in `src/lib/stores/engine-events.ts` (`apply`). `startEngine()` subscribes first, buffers early events, reads state, then replays them.
- **Notes**: Throttle (`Throttle` in `events.rs`, `FLUSH_AFTER` = 200 ms). Only `transferChanged` is coalesced. A `transferChanged` is sent immediately when it is the first seen for that job or when `state`, `error`, `gameId`, `attempt`, the step count, or any step `name`/`state` changed. A progress-only update (bytes, speed, step progress, log lines) is held; the latest per job wins and is flushed once 200 ms after the first held update (a busy stream cannot starve the flush). `transferRemoved` drops held updates for that id. `shutDown` flushes held updates first, then is sent. All other events pass through unchanged. If the broadcast receiver lags, the forwarder emits a synthetic `resync`. When the engine channel closes, held updates are flushed and the loop ends. Mock: `subscribe` in `src/lib/adapter/mock.ts` keeps a handler set; its `emit` delivers a `structuredClone` via `setTimeout(0)`, so events arrive after the causing call. No throttling in the mock.

### `p2p-event`

- **Since**: `0.3.0`
- **Payload**: one `P2pEvent` (`src-tauri/src/p2p/host.rs`; serde `tag = "type"`, `rename_all` and `rename_all_fields` camelCase), mirrored by `src/lib/p2p-types.ts`.
- **Emitted by**: `P2pHost::emit` (`host.rs`) calls the `Emit` closure built in `src-tauri/src/p2p/mod.rs` (`start`), which calls `handle.emit(EVENT_NAME, event)`; `EVENT_NAME = "p2p-event"`. Emit failures are logged with `eprintln!`.
- **Consumed by**: `src/lib/adapter/tauri-p2p.ts` (`subscribeP2p` = `listen<P2pEvent>('p2p-event', ...)`), handled in `src/lib/stores/p2p.svelte.ts` (`#apply`), which delegates `incomingChanged`, `outgoingChanged` and `extensionProgress` to `p2pOffers.apply` (`src/lib/stores/p2p-offers.svelte.ts`).
- **Notes**: No throttle in Rust, except the outgoing progress rate limit noted under `outgoingChanged`. Mock: `createMockP2p` (`src/lib/adapter/mock-p2p.ts`) keeps its own handler set; `emitP2p` delivers a `structuredClone` via `setTimeout(0)`; `subscribeP2p` adds/removes handlers.

## engine-event variants

### `engine-event.transferChanged`

- **Since**: `0.3.0`
- **Payload**: `job: TransferJob`
- **Emitted by**: engine crate (transfer lifecycle and progress). Passes through the throttle in `src-tauri/src/events.rs`.
- **Consumed by**: `engine-events.ts` -> `transfers.upsert(job)`. Also read by the Rust P2P host (`watch.rs` `job_changed`) via its own engine subscription, to track installs from received offers.
- **Notes**: Coalesced, see `engine-event`. Mock: `mock.ts` `emit` (line ~71) and `mock-p2p-offers.ts` (`host.emit`, simulated receive transfer).

### `engine-event.transferRemoved`

- **Since**: `0.3.0`
- **Payload**: `id: string` (job id)
- **Emitted by**: engine crate when a job is removed.
- **Consumed by**: `engine-events.ts` -> `transfers.drop(id)`.
- **Notes**: Never delayed; clears throttle state for the job. Mock: `mock.ts` (job removal, line ~154).

### `engine-event.gameStarted`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `sessionId: string | null`, `pid: number | null`
- **Emitted by**: engine crate, on game launch.
- **Consumed by**: `engine-events.ts` -> activity entry "Started <title>", `library.refresh`, then `sessions.started`. Also triggers `game_changed` in the P2P host.
- **Notes**: Mock: `mock.ts` (launch) with `sessionId`/`pid` null.

### `engine-event.gameExited`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `summary: ExitSummary` (`exitCode: number | null`, `playedSeconds: number`, `saveId: string | null`, `notices: LaunchNotice[]`, `errors: string[]`, `detached: boolean`)
- **Emitted by**: engine crate, when the game process ends.
- **Consumed by**: `engine-events.ts` -> `sessions.exited`, `library.refresh`, `saves.refresh`. Also P2P host `game_changed`.
- **Notes**: Mock: `mock.ts` (stop) sends `exitCode 0`, `playedSeconds 60`.

### `engine-event.gameStateChanged`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `state: GameState | null` (`Catalog | Available | Queued | Transferring | Staged | Installed | Running | Suspended | Broken`; `null` = game removed)
- **Emitted by**: engine crate on state transitions.
- **Consumed by**: `engine-events.ts` -> `null`: `library.remove` and `saves.drop`; otherwise `library.refresh`. Also P2P host `game_changed`.
- **Notes**: Mock: `mock.ts` `move`, `mock-edit.ts` (`Staged`, `Installed`), `mock-search.ts` (`Catalog`), `mock-play.ts` (`null` on uninstall), `mock-p2p-offers.ts` (`Transferring`, `Installed`).

### `engine-event.gameChanged`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`
- **Emitted by**: engine crate when a game's record/details change (edits, setup, processor, versions, scripts, compat).
- **Consumed by**: `engine-events.ts` -> `library.refresh` then `details.invalidate` for its canonical id. Also P2P host `game_changed`.
- **Notes**: Mock: `mock-edit.ts`, `mock-details.ts`, `mock-setup.ts`, `mock-versions.ts`, `mock-scripts.ts`, `mock-compat.ts`, `mock-processor.ts`.

### `engine-event.gameSuspended`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`
- **Emitted by**: engine crate when a running game is suspended.
- **Consumed by**: `engine-events.ts` -> activity entry "Suspended <title>", `library.refresh`.
- **Notes**: Mock: `mock-play.ts` `suspend`.

### `engine-event.gameResumed`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`
- **Emitted by**: engine crate when a suspended game resumes.
- **Consumed by**: `engine-events.ts` -> activity entry "Resumed <title>", `library.refresh`.
- **Notes**: Mock: `mock-play.ts` `suspend`.

### `engine-event.achievementUnlocked`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `apiName: string`, `unlockedAt: string` (ISO timestamp), `source?: string` (`file:<format>`, e.g. `file:gse`, when read from an achievement file; omitted for calls and IPC)
- **Emitted by**: engine crate (achievement tracking while a game runs).
- **Consumed by**: `engine-events.ts` -> `achievementUnlocked()` (toast, `src/lib/stores/achievement-toast.ts`).
- **Notes**: Mock: `mock-play.ts` `unlock`, fired by a timer while the game is `Running`.

### `engine-event.richPresence`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `platform: string`, `status: string | null`, `fields: Record<string, string>`
- **Emitted by**: engine crate (rich presence reported by the game or emulator).
- **Consumed by**: `engine-events.ts` has an explicit no-op case; nothing reads it yet.
- **Notes**: Not emitted by the mock.

### `engine-event.processorStarted`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `toolId: string`, `trigger: 'auto' | 'launch' | 'rerun'`
- **Emitted by**: engine crate when a game processor run begins.
- **Consumed by**: `engine-events.ts` -> `processor.started`, `compat.load`, `library.refresh`.
- **Notes**: Mock: `mock-processor.ts` (rerun, `trigger: 'rerun'`).

### `engine-event.processorFinished`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `record: ProcessorRecord`
- **Emitted by**: engine crate when a processor run ends.
- **Consumed by**: `engine-events.ts` -> `processor.finished`; a `failed` record adds a warning activity entry; then `compat.load`, `library.refresh`.
- **Notes**: Mock: `mock-processor.ts`.

### `engine-event.diagnostic`

- **Since**: `0.3.0`
- **Payload**: `diagnostic: Diagnostic` (`id: number`, `level: 'info' | 'warning' | 'error'`, `source: 'engine' | 'recovery' | 'extension' | 'launch' | 'transfer'`, `code: string`, `message: string`, `game: string | null`)
- **Emitted by**: engine crate.
- **Consumed by**: `engine-events.ts` -> activity log: `companion.failed` becomes "The in-game HUD did not start"; other `warning`/`error` levels are logged; `info` is ignored.
- **Notes**: Not emitted by the mock.

### `engine-event.saveConflict`

- **Since**: `0.3.0`
- **Payload**: `gameId: string`, `reason: 'conflictCopy' | 'changedOutside' | 'diverged'`, `saveId: string | null`
- **Emitted by**: engine crate (save sync).
- **Consumed by**: `engine-events.ts` -> `saves.markConflict`, warning activity entry, `saves.refresh`.
- **Notes**: Not emitted by the mock.

### `engine-event.extensionsChanged`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: engine crate when extensions are installed, removed or enabled.
- **Consumed by**: `engine-events.ts` -> `extensionConfig.clear()`, `extensions.reread()`. The P2P host also calls `reconcile()` (`watch.rs`) to start/stop the daemon.
- **Notes**: Mock: `mock-installs.ts` `changed`, `mock-p2p.ts` (`host.emit`); `mock.ts` also calls `p2p.sync()` on it.

### `engine-event.extensionConfigChanged`

- **Since**: `0.4.0`
- **Payload**: `id: string` (the extension's recorded id)
- **Emitted by**: engine crate after `set_extension_config` stored a config. Forwarded unchanged by `events.rs`.
- **Consumed by**: `engine-events.ts` -> `extensionConfig.reloadIfKnown(id)`, which reads that extension's settings again so every open form shows what is stored. It also calls `discord.configChanged(id)`, which reads the Discord defaults again. `extensionsChanged` clears every cached config instead.
- **Notes**: Mock: `mock-extension-config.ts` emits it after a valid `setExtensionConfig`.

### `engine-event.storageUsageChanged`

- **Since**: `0.4.0`
- **Payload**: `usage: StorageUsage`
- **Emitted by**: engine crate after every finished storage walk.
- **Consumed by**: `engine-events.ts` -> `storage.measured(usage)`.
- **Notes**: Not emitted by the mock.

### `engine-event.identityChanged`

- **Since**: `0.4.0`
- **Payload**: `state: 'none' | 'ready'` (the kind only)
- **Emitted by**: engine crate when this device gets a user identity (create, join, restore, or its data lands from sync) or loses it (another device revoked it).
- **Consumed by**: `engine-events.ts` -> `userIdentity.load()` reads the identity again, then the join requests, the store-id comparison, the friends and the profile.
- **Notes**: Mock: `mock-user-identity.ts` emits it after create, restore, and an approved join.

### `engine-event.deviceRevoked`

- **Since**: `0.4.0`
- **Payload**: `deviceId: string`
- **Emitted by**: engine crate when a device's certificate is revoked, here or by a merged op.
- **Consumed by**: `engine-events.ts` -> `userIdentity.load()`, then `joinApproval.refresh()`.
- **Notes**: Not emitted by the mock.

### `engine-event.initialSyncComplete`

- **Since**: `0.4.0`
- **Payload**: `dataset: string`
- **Emitted by**: engine crate when the first full pull of a dataset finishes on this device, once ever for each.
- **Consumed by**: `engine-events.ts` -> `userIdentity.datasetArrived(dataset)` for `identity`, `library` and `saves`, which ticks the "Syncing your library…" list; other datasets are ignored. `friends` is also accepted, from the mock only: core has no such dataset.
- **Notes**: Mock: `identity`, `library`, `saves` and `friends`, 1 s apart after an approved join.

### `engine-event.joinRequested`

- **Since**: `0.4.0`
- **Payload**: `requestId: string`, `deviceId: string`, `name: string`, `os: string`
- **Emitted by**: engine crate when another device asks to join this ready identity.
- **Consumed by**: `engine-events.ts` -> `joinApproval.requested(event)`, which reads `joinRequests()`, shows a notice and a toast with a Review action, and never opens a dialog.
- **Notes**: Carries no code and no times. Mock: `?join=incoming` emits one from "Steam Deck" (SteamOS) 2 s after load, only while the identity is ready; `?join=incoming-expire` gives it an 8 s life.

### `engine-event.storeIdMigrationProgress`

- **Since**: `0.4.0`
- **Payload**: `namespace: string`, `gameId: string`, `step: 'pending' | 'snapshot' | 'rename' | 'marked' | 'done' | 'failed'`, `done: number`, `total: number`
- **Emitted by**: engine crate while `migrateStoreId` runs, once per game and step. Not in core before 0.1.0-beta.12.
- **Consumed by**: `engine-events.ts` -> `storeIdMigration.progress(event)`, which updates that game's row in the migration dialog.
- **Notes**: `done` and `total` count games. Mock: emitted about 400 ms apart (`snapshot`, `rename`, `marked` per game) after `?legacy-store=1|fail`.

### `engine-event.hostSettingsChanged`

- **Since**: `0.4.0`
- **Payload**: `host: string`
- **Emitted by**: engine crate when a host's settings changed here or by a merged op.
- **Consumed by**: `engine-events.ts` -> `theme.hostChanged(host)`, which applies the stored look when the host is `lapis-launcher` and "Match my other devices" is on.
- **Notes**: Not emitted by the mock.

### `engine-event.gameExtensionSettingsChanged`

- **Since**: `0.4.0`
- **Payload**: `gameId: string`, `extensionId: string` (the recorded id)
- **Emitted by**: engine crate after `set_game_extension_settings` wrote something.
- **Consumed by**: `engine-events.ts` -> `discord.settingsChanged(gameId, extensionId)`, which reads the preview's game again.
- **Notes**: Not emitted by the mock.

### `engine-event.runAttributesChanged`

- **Since**: `0.4.0`
- **Payload**: `gameId: string`, `runId: string`, `attributes: Record<string, string>` (the whole map)
- **Emitted by**: engine crate when a live run's attributes really changed, in the order they were made.
- **Consumed by**: `engine-events.ts` (no store reads it yet).
- **Notes**: Mock: `mock-run-attributes.ts` emits it after a real change.

### `engine-event.connectivityChanged`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: engine crate when server connectivity changes.
- **Consumed by**: `engine-events.ts` -> `library.readAll()`.
- **Notes**: Not emitted by the mock.

### `engine-event.resync`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: the engine crate, and synthesised in `forward()` (`src-tauri/src/events.rs`) when the broadcast receiver reports `RecvError::Lagged`.
- **Consumed by**: `engine-events.ts` -> `readAll()` (full re-read). The P2P host also reconciles.
- **Notes**: Never delayed. Not emitted by the mock.

### `engine-event.shutDown`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: engine crate when the engine closes.
- **Consumed by**: `engine-events.ts` -> activity entry "The engine shut down". The P2P engine loop exits on it.
- **Notes**: In `Throttle::push`, held transfer updates are flushed before it. Not emitted by the mock.

## p2p-event variants

### `p2p-event.statusChanged`

- **Since**: `0.3.0`
- **Payload**: `status: P2pStatus` (`state: 'unavailable' | 'starting' | 'running' | 'incompatible' | 'failed'`, `detail: string | null`, `deviceId: string | null`, `deviceName: string | null`, `version: string | null`, `installed: boolean`, `enabled: boolean`)
- **Emitted by**: `status_loop` in `src-tauri/src/p2p/watch.rs`, on every supervisor status change (`host.status()` adds `installed`/`enabled` from the extension list).
- **Consumed by**: `p2p.svelte.ts` `#apply` -> takes the status, logs an activity entry when `state` changes, and re-reads the library (games can be sent only while running).
- **Notes**: Mock: `mock-p2p.ts` (`status()` after enable/retry/extension sync).

### `p2p-event.friendsChanged`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: `watch.rs` (`resync`, `stop_daemon_loop`, `pair.succeeded`, `peer.connected`/`disconnected`/`introduced`/`unintroduced` daemon events); `host.rs` (forget device); `outgoing_upkeep.rs` `remove_friend`.
- **Consumed by**: `p2p.svelte.ts` -> `refreshFriends()`.
- **Notes**: Mock: `mock-p2p.ts` (pair accept, rename, remove friend).

### `p2p-event.pairing`

- **Since**: `0.3.0`
- **Payload**: `ok: boolean`, `message: string`
- **Emitted by**: `watch.rs` `on_daemon_event`: `pair.succeeded` (`ok: true`, "Paired with <name>." or "Paired."; for a session started as a device pair, "Linked <name>. It now syncs with this device." or "Paired with <name>, but linking is not finished.") and `pair.failed` (`ok: false`, the daemon's `reason`).
- **Consumed by**: `p2p.svelte.ts` -> sets `pairNotice`, clears `pairing` on success, adds an activity entry.
- **Notes**: Mock: `mock-p2p.ts` (pair accept, success only).

### `p2p-event.incomingChanged`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: `incoming.rs` (`update`, `remove`, `on_offered`); `watch.rs` `resync`.
- **Consumed by**: `p2p-offers.svelte.ts` `apply` -> `readIncoming()`.
- **Notes**: Not emitted for `lapis-sync-*` offers from own (`full` role) devices; those are ignored by the launcher (see [p2p-daemon.md](p2p-daemon.md)). Mock: `mock-p2p-offers.ts` (offers, accept/decline/install).

### `p2p-event.outgoingChanged`

- **Since**: `0.3.0`
- **Payload**: none (`type` only)
- **Emitted by**: `outgoing.rs` `save_records`; `watch.rs` (`resync`; daemon `transfer.completed`/`transfer.failed` for outgoing; `transfer.accepted`/`transfer.progress` for outgoing).
- **Consumed by**: `p2p-offers.svelte.ts` `apply` -> `readOutgoing()`.
- **Notes**: Outgoing `transfer.accepted`/`transfer.progress` are rate limited to once per `PROGRESS_EVERY` in `watch.rs`. Mock: `mock-p2p-offers.ts`; a game upload now runs on to 100% (`bytesDone === bytesTotal`), and the `sending` and `sent` flags seed a share (see [friends-api.md](adapter/friends-api.md)). The launcher shows 'Sending N%' while `bytesDone < bytesTotal` and a 'Sent' pill at 100%.

### `p2p-event.connectionChanged`

- **Since**: `0.4.0`
- **Payload**: none (`type` only)
- **Emitted by**: `watch.rs` on the daemon event `nat.changed` (the daemon subscription lists `nat.*`); `connection_host.rs` `set_connection_settings` after a save.
- **Consumed by**: `connection.svelte.ts` (its own `subscribeP2p` handler re-reads the status; `p2p.svelte.ts` hands it to `p2pOffers.apply`, which ignores it).
- **Notes**: Re-read `p2pConnectionStatus` when it arrives. Mock: `mock-connection.ts` emits it after a save and after a restart, through a handler set joined to `subscribeP2p` in `mock.ts`.

### `p2p-event.extensionProgress`

- **Since**: `0.3.0`
- **Payload**: `offerId: string`, `bytesDone: number` (Rust `u64`), `bytesTotal: number` (Rust `u64`)
- **Emitted by**: `incoming_install.rs` (progress callback of `pull_extension` while installing a received extension offer).
- **Consumed by**: `p2p-offers.svelte.ts` `apply` -> `progress[offerId] = { done, total }`.
- **Notes**: Mock: `mock-p2p-offers.ts` (stepped progress for a simulated extension install).

### `engine-event.syncStateChanged`

- **Since**: `0.4.0`
- **Payload**: `state: SyncEventState` (`syncing | synced | idle | offline | error | authRequired | locked | degraded`), `remoteId?: string`, `gameIds?: string[]`, `datasets?: Dataset[]`, `error?: { code, message }`
- **Emitted by**: engine crate (core v0.1.0-beta.9). A sync pass for one remote started, ended or could not run.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: `mock-sync.ts` (`syncNow`).

### `engine-event.friendChanged`

- **Since**: `0.4.0`
- **Payload**: `userId: string`, `state: 'outgoing' | 'incoming' | 'friend' | 'blocked' | 'none'`
- **Emitted by**: engine crate when a friend record changes. Removal and unblock say `none` (the record is gone). Not in core before 0.1.0-beta.12.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which reads the list again.
- **Notes**: Mock: every call that changes a record, and an accepted invite (`outgoing`, then `friend` 3 s later).

### `engine-event.friendRequestReceived`

- **Since**: `0.4.0`
- **Payload**: `userId: string`, `displayName?: string`
- **Emitted by**: engine crate when an unknown user says hello. Not in core before 0.1.0-beta.12.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`: reads the list and documents, and shows one toast "<name> wants to be friends" with a Review button, unless that user was already incoming.
- **Notes**: Mock: `?friends=incoming`, 2 s after load.

### `engine-event.friendDocumentsChanged`

- **Since**: `0.4.0`
- **Payload**: `userId: string`, `kinds: string[]`
- **Emitted by**: engine crate when a friend's profile, presence or stats document is replaced by a newer one.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which reads their documents again.
- **Notes**: Mock: `?friends=live`.

### `engine-event.friendPresenceChanged`

- **Since**: `0.4.0`
- **Payload**: `userId: string`, `online: boolean`, `inGame?: {canonicalId, name}`
- **Emitted by**: engine crate on every change of `online` or `inGame`, going offline included. Not in core before 0.1.0-beta.12.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which patches the friend in place.
- **Notes**: Mock: `?friends=live`. The HUD gets a narrower notice (offline to online and new games only), gated by core's friend settings (`friend_settings`, `toastsInGame`).

### `engine-event.storeIdCollision`

- **Since**: `0.4.0`
- **Payload**: `namespace: string`, `friendUserId: string`, `shouldChange: boolean`
- **Emitted by**: engine crate when a friend's store id equals ours. Not in core before 0.1.0-beta.12.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which keeps it in `friends.collisions`.
- **Notes**: Mock: `?friends=collision` and `collision-keep`.

### `engine-event.identityRotationSeen`

- **Since**: `0.4.0`
- **Payload**: `oldUserId: string`, `newUserId: string`
- **Emitted by**: engine crate when a friend announces a new user key.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which reads the list; the rotation is on `FriendDto.pendingRotation`.
- **Notes**: Mock: `?friends=rotation`.

### `engine-event.friendRotated`

- **Since**: `0.4.0`
- **Payload**: `oldUserId: string`, `newUserId: string`
- **Emitted by**: engine crate after `accept_rotation`, once the record has the new user id.
- **Consumed by**: `engine-events.ts` -> `friends.apply(event)`, which reads the list, the new friend's documents and the collisions again.
- **Notes**: Mock: `acceptRotation`.

### `engine-event.conflictDetected`

- **Since**: `0.4.0`
- **Payload**: `conflictId: string`, `dataset: Dataset`, `gameId: string`
- **Emitted by**: engine crate (core v0.1.0-beta.9). Two devices' save histories diverged.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: Not emitted by the mock.

### `engine-event.conflictResolved`

- **Since**: `0.4.0`
- **Payload**: `conflictId: string`, `gameId: string`, `saveId: string` (the merge node), `byDeviceId: string`
- **Emitted by**: engine crate (core v0.1.0-beta.9). A save conflict no longer exists, resolved here or on another device.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: `mock-sync.ts` (`resolveConflict`).

### `engine-event.remotesChanged`

- **Since**: `0.4.0`
- **Payload**: none (`type` only)
- **Emitted by**: engine crate (core v0.1.0-beta.9). A remote was added, changed, removed or reported another status.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: `mock-sync.ts`.

### `engine-event.devicesChanged`

- **Since**: `0.4.0`
- **Payload**: none (`type` only)
- **Emitted by**: engine crate (core v0.1.0-beta.9). A device was added, renamed or forgotten.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: `mock-sync.ts` (`setDeviceName`, `forgetDevice`).

### `engine-event.saveFetchProgress`

- **Since**: `0.4.0`
- **Payload**: `gameId: string`, `saveId: string`, `bytesDone: number`, `bytesTotal: number`
- **Emitted by**: engine crate (core v0.1.0-beta.9). Blobs of a save node are being fetched; at most four a second per fetch, and one at the end.
- **Consumed by**: nothing yet; the Devices & Remotes UI and the stores follow.
- **Notes**: Mock: `mock-sync.ts` (`fetchSave`, one event at the end).

### `engine-event.extensionNotification`

- **Since**: `0.4.0`
- **Payload**: `id: string`, `method: string`, `params: unknown`
- **Emitted by**: engine crate (core v0.1.0-beta.9). A notification of an extension's process that the engine does not handle itself.
- **Consumed by**: `stores/discord.svelte.ts`: `statusChanged` of `lapis-discord` updates the status chip in Settings > Discord (`discord_status` shape).
- **Notes**: Mock: `mock-discord.ts` emits `statusChanged` for `lapis-discord` after a config save changes what is shown.

### `engine-event.extensionProcessChanged`

- **Since**: `0.4.0`
- **Payload**: `id: string`, `state: starting | running | backoff | failed | stopped`, `restarts: number`, `message?: string`
- **Emitted by**: engine crate (core v0.1.0-beta.9). The long-lived process of a Remote or Service extension changed state.
- **Consumed by**: `stores/discord.svelte.ts` (`processChanged`): when `lapis-discord` starts or stops, the status chip in Settings > Discord asks the extension again, if it was shown. Nothing else yet.
- **Notes**: Mock: `mock-sync.ts` (`addRemote`, `removeRemote`).

