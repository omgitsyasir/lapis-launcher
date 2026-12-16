# SyncApi

Sync, remotes and devices (core v0.1.0-beta.9). Source: `src/lib/sync-types.ts`; live: `adapter/tauri-sync.ts`; mock: `adapter/mock-sync.ts` (starting state in `mock-sync-seed.ts`). Commands are in [sync](../commands/sync.md). Events arrive on `subscribe` (`syncStateChanged`, `conflictDetected`, `conflictResolved`, `remotesChanged`, `devicesChanged`, `saveFetchProgress`, `extensionNotification`, `extensionProcessChanged`).

The mock is stateful and in memory. `sample` (and `auto`) has three remotes, all of `lapis-remote-store` with `config.backend` (Google Drive, `ok`, encrypted, 1.2 GB of 15 GB, all six datasets; an S3 bucket, `saves` only, `authRequired` with action `editConfig` because it has no keys; OneDrive, no encryption, `authRequired` with action `authorize`), two devices (Desktop, which is this one, and Steam Deck seen 2 h ago), one save conflict on the library game at index 4 (`CONFLICT_INDEX` in `mock-game-sync.ts`, an installed game; it also gives the games their `GameEntity.sync`: indexes 0 and 7 synced 4 min ago, 1 syncing, 3 synced 95 min ago, 4 conflict, the rest not synced), save nodes for the first game across two devices (one not local), one pending launch action on the first game from Steam Deck, and one merged record (`ALIAS_ID`, on the library game at index `ALIAS_INDEX` 1) that `splitAlias` shows apart. `empty` has no remotes, no `GameEntity.sync`, only this device and nothing pending. Mock errors use the engine's codes.

### `syncStatus`

- **Since**: `0.4.0`
- **Signature**: `syncStatus(): Promise<SyncStatus>`
- **Params**: none
- **Result**: `SyncStatusDto` (`{ state, deviceId, clock, pendingOps, lastSyncAt, conflicts, missingBlobs, remotes }`)
- **Errors**: none
- **Events**: none
- **Live**: [`sync_status`](../commands/sync.md#sync_status)
- **Mock**: Derived from the mock state.
- **Notes**: How syncing stands. `state` is `disabled` while no remote is registered. `remotes` lists every instance as a `RemoteDto`.

### `syncNow`

- **Since**: `0.4.0`
- **Signature**: `syncNow(remoteId?: string): Promise<SyncPassReport>`
- **Params**: `remote_id`: optional `String`, `remoteId`
- **Result**: `SyncPassReport` (`{ remotes: RemotePassReport[] }`)
- **Errors**: `sync.remoteNotFound`; `sync.remoteFailed` (`data.code` is the remote's code) when one remote is named and its pass failed
- **Events**: `syncStateChanged`, `saveFetchProgress`, `gameChanged`, `conflictDetected`, `conflictResolved`, `devicesChanged`
- **Live**: [`sync_now`](../commands/sync.md#sync_now)
- **Mock**: Emits `syncStateChanged` (`syncing`, then after 600 ms the result; a game that was syncing or waiting becomes synced and emits `gameChanged`); an `authRequired` remote named alone fails with `sync.remoteFailed`.
- **Notes**: Runs a pass for the named remote, or for every one in parallel, and returns when each has ended. With several remotes a failure is in that remote's `RemotePassReport.error` and the call succeeds. The engine also passes by itself (at open, on change, on an interval).

### `listConflicts`

- **Since**: `0.4.0`
- **Signature**: `listConflicts(gameId?: string): Promise<SyncConflict[]>`
- **Params**: `game_id`: optional `Uuid`, `gameId`
- **Result**: `SyncConflictDto[]`: `{ id, dataset, gameId, detectedAt, sides }`; this device's side first
- **Errors**: `store.*`
- **Events**: none
- **Live**: [`list_conflicts`](../commands/sync.md#list_conflicts)
- **Mock**: The seeded conflict until it is resolved.
- **Notes**: The open save conflicts of one game, or of every game, by detection time.

### `resolveConflict`

- **Since**: `0.4.0`
- **Signature**: `resolveConflict(conflictId: string, choice: ConflictChoice): Promise<ResolveResult>`
- **Params**: `conflict_id`: `String`, `conflictId`; `choice`: `keepLocal`, `keepRemote` or `keepBoth`
- **Result**: `{ saveId }`, the merge node
- **Errors**: `sync.conflictNotFound`, `sync.blobMissing`, `game.running`, `game.notInstalled`
- **Events**: `conflictResolved`, `gameChanged`
- **Live**: [`resolve_conflict`](../commands/sync.md#resolve_conflict)
- **Mock**: Removes the conflict, marks the game synced, emits `conflictResolved` and `gameChanged`; unknown ids are `sync.conflictNotFound`, and a running game is `game.running`.
- **Notes**: Writes one merge node whose parents are every head. Refused while the game runs. `keepRemote` fetches the other head's files first.

### `devices`

- **Since**: `0.4.0`
- **Signature**: `devices(): Promise<DeviceDto[]>`
- **Params**: none
- **Result**: `DeviceDto[]` (`{ deviceId, name, os, isThisDevice, lastSeenAt, lastSyncAt, via }`), this device first
- **Errors**: none
- **Events**: none
- **Live**: [`devices`](../commands/sync.md#devices)
- **Mock**: Three devices in `sample`, one in `empty`.
- **Notes**: The devices with a live record. A forgotten device is left out until it writes its record again.

### `setDeviceName`

- **Since**: `0.4.0`
- **Signature**: `setDeviceName(name: string): Promise<void>`
- **Params**: `name`: `String`
- **Result**: `void`
- **Errors**: `sync.invalidDeviceName`
- **Events**: `devicesChanged`
- **Live**: [`set_device_name`](../commands/sync.md#set_device_name)
- **Mock**: Renames this device; emits `devicesChanged` unless unchanged; `sync.invalidDeviceName` for a bad name.
- **Notes**: Names this device for every device. Trimmed; 1 to 128 bytes, no control characters. Nothing is written, and no event sent, when the name is unchanged.

### `forgetDevice`

- **Since**: `0.4.0`
- **Signature**: `forgetDevice(deviceId: string): Promise<void>`
- **Params**: `device_id`: `String`, `deviceId`
- **Result**: `void`
- **Errors**: `sync.thisDevice`
- **Events**: `devicesChanged`
- **Live**: [`forget_device`](../commands/sync.md#forget_device)
- **Mock**: Removes the device and emits `devicesChanged`; this device is `sync.thisDevice`.
- **Notes**: Hides another device's record; its data stays and it shows again when it writes its record. Unknown ids are a no-op.

### `saveNodes`

- **Since**: `0.4.0`
- **Signature**: `saveNodes(gameId: string): Promise<SaveNode[]>`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `SaveNodeDto[]`, newest first, from every device
- **Errors**: `store.*`
- **Events**: none
- **Live**: [`save_nodes`](../commands/sync.md#save_nodes)
- **Mock**: Nodes for the first game only.
- **Notes**: `blobsLocal` is true when the manifest and every file are on this device.

### `fetchSave`

- **Since**: `0.4.0`
- **Signature**: `fetchSave(gameId: string, saveId: string): Promise<void>`
- **Params**: `game_id`: `Uuid`, `gameId`; `save_id`: `String`, `saveId`
- **Result**: `void`
- **Errors**: `saves.snapshotMissing`, `sync.blobMissing` (`data.retryable`)
- **Events**: `saveFetchProgress`
- **Live**: [`fetch_save`](../commands/sync.md#fetch_save)
- **Mock**: Emits `saveFetchProgress` four times, 120 ms apart (`FETCH_STEPS`, `FETCH_STEP_MS` in `mock-sync-extras.ts`), then marks the node local; unknown nodes are `saves.snapshotMissing`.
- **Notes**: Makes a save node's manifest and files local, asking each remote in turn. The Saves & Launch tab fetches before it restores a node that is on another device, and shows the progress.

### `splitAlias`

- **Since**: `0.4.0`
- **Signature**: `splitAlias(aliasId: string): Promise<GameEntity>`
- **Params**: `alias_id`: `Uuid`, `aliasId`
- **Result**: `GameEntity`, the record that was merged away, shown apart again
- **Errors**: `sync.notAnAlias`; `lapis.needsCore`
- **Events**: `gameChanged`
- **Live**: [`split_alias`](../commands/sync.md#split_alias)
- **Mock**: Removes the alias from the game that has it, adds a not installed record under the alias id, emits `gameChanged` for both and returns the new record; any other id is `sync.notAnAlias`.
- **Notes**: Undoes the merge of two records of one game on every device. **Core v0.1.0-beta.9 documents this call but does not compile it in**, so the command answers `lapis.needsCore` until the pin moves to a tag that has it. The game settings menu then drops "These are different games", with no message.

### `pendingActions`

- **Since**: `0.4.0`
- **Signature**: `pendingActions(gameId: string): Promise<PendingAction[]>`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `PendingActionDto[]`: `{ actionId, action, fromDeviceId, fromDeviceName, reason }`
- **Errors**: `store.*`; `lapis.needsCore`
- **Events**: none
- **Live**: [`pending_actions`](../commands/sync.md#pending_actions)
- **Mock**: One action on the first game until accepted or rejected.
- **Notes**: Launch actions another device wrote that wait for this device's decision; they cannot be launched until accepted. **Answers `lapis.needsCore` on core v0.1.0-beta.9** (see `split_alias`); the game page then shows no review notice and no error.

### `acceptActions`

- **Since**: `0.4.0`
- **Signature**: `acceptActions(gameId: string, ids: string[]): Promise<void>`
- **Params**: `game_id`: `Uuid`, `gameId`; `ids`: `Vec<String>`
- **Result**: `void`
- **Errors**: `sync.actionNotPending`; `lapis.needsCore`
- **Events**: `gameChanged`
- **Live**: [`accept_actions`](../commands/sync.md#accept_actions)
- **Mock**: Removes the pending action, emits `gameChanged`; `sync.actionNotPending` for others.
- **Notes**: Lets this device launch the actions. Every id must be pending, else nothing is written. The decision stays on this device. **Answers `lapis.needsCore` on core v0.1.0-beta.9.**

### `rejectActions`

- **Since**: `0.4.0`
- **Signature**: `rejectActions(gameId: string, ids: string[]): Promise<void>`
- **Params**: `game_id`: `Uuid`, `gameId`; `ids`: `Vec<String>`
- **Result**: `void`
- **Errors**: `sync.actionNotPending`; `lapis.needsCore`
- **Events**: `gameChanged`
- **Live**: [`reject_actions`](../commands/sync.md#reject_actions)
- **Mock**: Same as `acceptActions` in the mock.
- **Notes**: Hides the actions on this device only. **Answers `lapis.needsCore` on core v0.1.0-beta.9.**

### `remotes`

- **Since**: `0.4.0`
- **Signature**: `remotes(): Promise<RemoteDto[]>`
- **Params**: none
- **Result**: `RemoteDto[]`, oldest first: `{ remoteId, extensionId, name, datasets, config, secretsSet, secretStoreAvailable, status, lastSyncAt }`
- **Errors**: none
- **Events**: none
- **Live**: [`remotes`](../commands/sync.md#remotes)
- **Mock**: Three remotes in `sample`, none in `empty`.
- **Notes**: `config` has no secrets; `secretsSet` lists the pointers of the secrets in the keychain, never their values. `status` is memory only.

### `addRemote`

- **Since**: `0.4.0`
- **Signature**: `addRemote(extensionId: string, config: Record<string, unknown>, name?: string): Promise<RemoteDto>`
- **Params**: `extension_id`: `String`, `extensionId`; `config`: JSON; `name`: optional `String`
- **Result**: `RemoteDto`
- **Errors**: `extension.notFound`, `sync.notARemote`, `sync.invalidRemoteConfig` (`data.paths`), `extension.secretStoreUnavailable`, `extension.notRunning`
- **Events**: `remotesChanged`, `extensionProcessChanged`
- **Live**: [`add_remote`](../commands/sync.md#add_remote)
- **Mock**: Knows `lapis-remote-store` only. `config.backend` must be one of the schema's; `s3` needs `bucket`, `webdav` `endpoint`, `fs` `root`; a missing one is `sync.invalidRemoteConfig` with `data.paths` (`/backend` for no or an unknown backend); unknown extensions are `extension.notFound`. Secret fields (`secretAccessKey`, `password`, `clientSecret`) are kept out of `config` and listed in `secretsSet`. The first status: `authRequired` with action `authorize` for `gdrive`, `onedrive` and `dropbox`; `authRequired` with action `editConfig` for `s3` without `accessKeyId` and `secretAccessKey`, or `webdav` without `username` and `password`; otherwise `ok`, or `locked` with action `create` (a passphrase is still to be set) unless `encryption` is `none`.
- **Notes**: Checks `config` against the extension's schema, keeps secrets in the keychain and starts the extension's process. A status of `authRequired` or `locked` is a normal result.

### `updateRemote`

- **Since**: `0.4.0`
- **Signature**: `updateRemote(remoteId: string, config: Record<string, unknown>): Promise<RemoteDto>`
- **Params**: `remote_id`: `String`, `remoteId`; `config`: JSON
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig`, `extension.secretStoreUnavailable`
- **Events**: `remotesChanged`
- **Live**: [`update_remote`](../commands/sync.md#update_remote)
- **Mock**: Same checks as `addRemote`. Both S3 keys (or both WebDAV login fields) move an `editConfig` remote on; a changed `clientId` makes the remote `authRequired` again.
- **Notes**: Replaces the config. A secret field set to a string sets it, `null` clears it, an absent field keeps it.

### `renameRemote`

- **Since**: `0.4.0`
- **Signature**: `renameRemote(remoteId: string, name: string): Promise<RemoteDto>`
- **Params**: `remote_id`: `String`, `remoteId`; `name`: `String`
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig` (`data.paths` `['/name']`)
- **Events**: `remotesChanged`
- **Live**: [`rename_remote`](../commands/sync.md#rename_remote)
- **Mock**: Trims; a bad name is `sync.invalidRemoteConfig` with `['/name']`.
- **Notes**: The name is trimmed, 1 to 128 bytes, without control characters.

### `setRemoteDatasets`

- **Since**: `0.4.0`
- **Signature**: `setRemoteDatasets(remoteId: string, datasets: Dataset[]): Promise<RemoteDto>`
- **Params**: `remote_id`: `String`, `remoteId`; `datasets`: `Dataset[]`
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig` (`data.paths` `['/datasets']`)
- **Events**: `remotesChanged`
- **Live**: [`set_remote_datasets`](../commands/sync.md#set_remote_datasets)
- **Mock**: Keeps the engine's order; datasets the extension does not carry are `sync.invalidRemoteConfig` with `['/datasets']`.
- **Notes**: A non-empty subset of the datasets the remote's extension carries, in the engine's order.

### `removeRemote`

- **Since**: `0.4.0`
- **Signature**: `removeRemote(remoteId: string): Promise<void>`
- **Params**: `remote_id`: `String`, `remoteId`
- **Result**: `void`
- **Errors**: `sync.remoteNotFound`
- **Events**: `remotesChanged`, `extensionProcessChanged`
- **Live**: [`remove_remote`](../commands/sync.md#remove_remote)
- **Mock**: Emits `remotesChanged`, and `extensionProcessChanged` when it was the last of its extension.
- **Notes**: Forgets the remote, its sync state and keychain entries. What was synced stays.

### `extensionProcesses`

- **Since**: `0.4.0`
- **Signature**: `extensionProcesses(): Promise<ExtensionProcess[]>`
- **Params**: none
- **Result**: `ExtensionProcessDto[]`: `{ id, kind, state, restarts, message? }`, sorted by id
- **Errors**: none
- **Events**: none
- **Live**: [`extension_processes`](../commands/sync.md#extension_processes)
- **Mock**: One running process per extension that has a remote.
- **Notes**: The process of every Remote or Service extension that has one now; for a window that was not listening to `extensionProcessChanged`.

### `remoteCall`

- **Since**: `0.4.0`
- **Signature**: `remoteCall(extensionId: string, remoteId: string, method: RemoteMethod, params?: Record<string, unknown>): Promise<unknown>`
- **Params**: `extension_id`: `String`, `extensionId`; `remote_id`: `String`, `remoteId`; `method`: `String`; `params`: JSON object (`null` is `{}`)
- **Result**: The sidecar's answer, unchanged
- **Errors**: `extension.callNotAllowed` (a method outside the allow-list, or params that are not an object; the engine is not reached), `sync.remoteNotFound`, `extension.callFailed`, `extension.callTimeout`, `extension.notRunning`
- **Events**: none; a refresh may emit `remotesChanged` and `syncStateChanged`
- **Live**: [`remote_call`](../commands/sync.md#remote_call)
- **Mock**: Same allow-list (`extension.callNotAllowed`). `authorize` answers `{ authUrl }` and, 1.5 s later (the browser sign-in), moves `authRequired` on (to `ok`, or `locked` with action `create` for an encrypted remote) and emits `remotesChanged`; `unlock` with passphrase `wrong` is `sync.remoteFailed` with `data.code` `remote.wrong-passphrase`, an empty one is `remote.passphrase-needed`; with `create: true` a remote waiting for its first passphrase (action `create`) takes any non-empty one and moves to `ok`, and one that already has a passphrase answers `remote.passphrase-exists`; `lock` makes an encrypted remote `locked`.
- **Notes**: The page sends `unlock` as `{ passphrase, create }`: `create: true` when `status.action` is `create` (set the first passphrase), `create: false` when it is `unlock` (P4-core-06). Calls `engine.extension_call` with `params.remoteId` set. **Only `authorize`, `test`, `unlock`, `lock` and `status` are allowed**; every other method is refused here with `extension.callNotAllowed`, and the generic `extension_call` is not a command. Params and results can hold passphrases and tokens, so they are never logged.

### `remoteSchema`

- **Since**: `0.4.0`
- **Signature**: `remoteSchema(extensionId: string): Promise<RemoteSchema>`
- **Params**: `extension_id`: `String`, `extensionId`
- **Result**: `{ instanceSchema, datasets?, maxInstances? }`
- **Errors**: `extension.notFound`, `extension.notRemote`, `extension.invalidManifest`
- **Events**: none
- **Live**: [`remote_schema`](../commands/sync.md#remote_schema)
- **Mock**: The `lapis-remote-store` 0.1.0-beta.2 schema (`backend` choice of `s3`, `gdrive`, `onedrive`, `dropbox`, `webdav`, `fs`; `encryption`; the S3, WebDAV and OAuth client fields); any other id is `extension.notFound`.
- **Notes**: What the form for "Add cloud or folder" is built from. Which fields belong to which backend is the launcher's own knowledge (`remote-form-logic.ts`), since the schema is flat.

### `openExternalUrl`

- **Since**: `0.4.0`
- **Signature**: `openExternalUrl(url: string): Promise<void>`
- **Params**: `url`: `String`
- **Result**: Resolves once the browser was started.
- **Errors**: `url.invalid`, `url.openFailed`
- **Events**: none
- **Live**: [`open_external_url`](../commands/sync.md#open_external_url)
- **Mock**: Checks the address the same way (`isOpenableUrl` in `sync-logic.ts`), then calls `window.open`.
- **Notes**: Used to open the `authUrl` that `remoteCall(..., 'authorize')` returns.

### `oauthProviders`

- **Since**: `0.4.0`
- **Signature**: `oauthProviders(): Promise<OAuthProviders>`
- **Params**: none
- **Result**: `{ gdrive: bool, onedrive: bool, dropbox: bool }`
- **Errors**: none
- **Events**: none
- **Live**: [`oauth_providers`](../commands/sync.md#oauth_providers)
- **Mock**: `gdrive` and `dropbox` true, `onedrive` false.
- **Notes**: Which providers this build has a client id for. **Booleans only, never the ids or secrets.** The window uses it to choose a Sign in button or the Advanced client-id field. See Host params.

