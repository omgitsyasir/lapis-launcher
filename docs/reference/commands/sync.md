# sync commands

Syncing, remotes and devices (core v0.1.0-beta.9). Thin wrappers on the engine in `src-tauri/src/commands/sync.rs` (status, passes, conflicts, devices, save nodes, launch actions) and `sync_remotes.rs` (remotes, extension processes, `remote_call`, `oauth_providers`, `remote_schema`, `open_external_url`). DTOs pass through as core serializes them (camelCase); types are in `src/lib/sync-types.ts`. Every error is an `EngineError { code, message, data? }`, and `EngineState::engine()` fails with the engine's startup error if the engine did not open. The Settings page Devices & sync uses them (`SyncPanel`, `stores/sync.svelte.ts`).

### `sync_status`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `SyncStatusDto` (`{ state, deviceId, clock, pendingOps, lastSyncAt, conflicts, missingBlobs, remotes }`)
- **Errors**: none
- **Events**: none
- **Example**: `syncStatus: () => invoke('sync_status')`
- **Notes**: How syncing stands. `state` is `disabled` while no remote is registered. `remotes` lists every instance as a `RemoteDto`.

### `sync_now`

- **Since**: `0.4.0`
- **Params**: `remote_id`: optional `String`, `remoteId`
- **Result**: `SyncPassReport` (`{ remotes: RemotePassReport[] }`)
- **Errors**: `sync.remoteNotFound`; `sync.remoteFailed` (`data.code` is the remote's code) when one remote is named and its pass failed
- **Events**: `syncStateChanged`, `saveFetchProgress`, `gameChanged`, `conflictDetected`, `conflictResolved`, `devicesChanged`
- **Example**: `syncNow(remoteId?` -> `invoke('sync_now', ...)`
- **Notes**: Runs a pass for the named remote, or for every one in parallel, and returns when each has ended. With several remotes a failure is in that remote's `RemotePassReport.error` and the call succeeds. The engine also passes by itself (at open, on change, on an interval).

### `list_conflicts`

- **Since**: `0.4.0`
- **Params**: `game_id`: optional `Uuid`, `gameId`
- **Result**: `SyncConflictDto[]`: `{ id, dataset, gameId, detectedAt, sides }`; this device's side first
- **Errors**: `store.*`
- **Events**: none
- **Example**: `listConflicts(gameId?` -> `invoke('list_conflicts', ...)`
- **Notes**: The open save conflicts of one game, or of every game, by detection time.

### `resolve_conflict`

- **Since**: `0.4.0`
- **Params**: `conflict_id`: `String`, `conflictId`; `choice`: `keepLocal`, `keepRemote` or `keepBoth`
- **Result**: `{ saveId }`, the merge node
- **Errors**: `sync.conflictNotFound`, `sync.blobMissing`, `game.running`, `game.notInstalled`
- **Events**: `conflictResolved`, `gameChanged`
- **Example**: `resolveConflict(conflictId` -> `invoke('resolve_conflict', ...)`
- **Notes**: Writes one merge node whose parents are every head. Refused while the game runs. `keepRemote` fetches the other head's files first.

### `devices`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `DeviceDto[]` (`{ deviceId, name, os, isThisDevice, lastSeenAt, lastSyncAt, via }`), this device first
- **Errors**: none
- **Events**: none
- **Example**: `devices: () => invoke('devices')`
- **Notes**: The devices with a live record. A forgotten device is left out until it writes its record again.

### `set_device_name`

- **Since**: `0.4.0`
- **Params**: `name`: `String`
- **Result**: `void`
- **Errors**: `sync.invalidDeviceName`
- **Events**: `devicesChanged`
- **Example**: `setDeviceName(name` -> `invoke('set_device_name', ...)`
- **Notes**: Names this device for every device. Trimmed; 1 to 128 bytes, no control characters. Nothing is written, and no event sent, when the name is unchanged.

### `forget_device`

- **Since**: `0.4.0`
- **Params**: `device_id`: `String`, `deviceId`
- **Result**: `void`
- **Errors**: `sync.thisDevice`
- **Events**: `devicesChanged`
- **Example**: `forgetDevice(deviceId` -> `invoke('forget_device', ...)`
- **Notes**: Hides another device's record; its data stays and it shows again when it writes its record. Unknown ids are a no-op.

### `save_nodes`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `SaveNodeDto[]`, newest first, from every device
- **Errors**: `store.*`
- **Events**: none
- **Example**: `saveNodes(gameId` -> `invoke('save_nodes', ...)`
- **Notes**: `blobsLocal` is true when the manifest and every file are on this device.

### `fetch_save`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `save_id`: `String`, `saveId`
- **Result**: `void`
- **Errors**: `saves.snapshotMissing`, `sync.blobMissing` (`data.retryable`)
- **Events**: `saveFetchProgress`
- **Example**: `fetchSave(gameId` -> `invoke('fetch_save', ...)`
- **Notes**: Makes a save node's manifest and files local, asking each remote in turn.

### `split_alias`

- **Since**: `0.4.0`
- **Params**: `alias_id`: `Uuid`, `aliasId`
- **Result**: `GameEntity`, the record that was merged away, shown apart again
- **Errors**: `sync.notAnAlias`
- **Events**: `gameChanged`
- **Example**: `splitAlias(aliasId` -> `invoke('split_alias', ...)`
- **Notes**: Undoes the merge of two records of one game on every device. Needs core `0.1.0-beta.10` (rev `78b8dd6`).

### `pending_actions`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `PendingActionDto[]`: `{ actionId, action, fromDeviceId, fromDeviceName, reason }`
- **Errors**: `store.*`
- **Events**: none
- **Example**: `pendingActions(gameId` -> `invoke('pending_actions', ...)`
- **Notes**: Launch actions another device wrote that wait for this device's decision; they cannot be launched until accepted. Needs core `0.1.0-beta.10`.

### `accept_actions`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `ids`: `Vec<String>`
- **Result**: `void`
- **Errors**: `sync.actionNotPending`
- **Events**: `gameChanged`
- **Example**: `acceptActions(gameId` -> `invoke('accept_actions', ...)`
- **Notes**: Lets this device launch the actions. Every id must be pending, else nothing is written. The decision stays on this device. Needs core `0.1.0-beta.10`.

### `reject_actions`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `ids`: `Vec<String>`
- **Result**: `void`
- **Errors**: `sync.actionNotPending`
- **Events**: `gameChanged`
- **Example**: `rejectActions(gameId` -> `invoke('reject_actions', ...)`
- **Notes**: Hides the actions on this device only. Needs core `0.1.0-beta.10`.

### `remotes`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `RemoteDto[]`, oldest first: `{ remoteId, extensionId, name, datasets, config, secretsSet, secretStoreAvailable, status, lastSyncAt }`
- **Errors**: none
- **Events**: none
- **Example**: `remotes: () => invoke('remotes')`
- **Notes**: `config` has no secrets; `secretsSet` lists the pointers of the secrets in the keychain, never their values. `status` is memory only.

### `add_remote`

- **Since**: `0.4.0`
- **Params**: `extension_id`: `String`, `extensionId`; `config`: JSON; `name`: optional `String`
- **Result**: `RemoteDto`
- **Errors**: `extension.notFound`, `sync.notARemote`, `sync.invalidRemoteConfig` (`data.paths`), `extension.secretStoreUnavailable`, `extension.notRunning`
- **Events**: `remotesChanged`, `extensionProcessChanged`
- **Example**: `addRemote(extensionId` -> `invoke('add_remote', ...)`
- **Notes**: Checks `config` against the extension's schema, keeps secrets in the keychain and starts the extension's process. A status of `authRequired` or `locked` is a normal result.

### `update_remote`

- **Since**: `0.4.0`
- **Params**: `remote_id`: `String`, `remoteId`; `config`: JSON
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig`, `extension.secretStoreUnavailable`
- **Events**: `remotesChanged`
- **Example**: `updateRemote(remoteId` -> `invoke('update_remote', ...)`
- **Notes**: Replaces the config. A secret field set to a string sets it, `null` clears it, an absent field keeps it.

### `rename_remote`

- **Since**: `0.4.0`
- **Params**: `remote_id`: `String`, `remoteId`; `name`: `String`
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig` (`data.paths` `['/name']`)
- **Events**: `remotesChanged`
- **Example**: `renameRemote(remoteId` -> `invoke('rename_remote', ...)`
- **Notes**: The name is trimmed, 1 to 128 bytes, without control characters.

### `set_remote_datasets`

- **Since**: `0.4.0`
- **Params**: `remote_id`: `String`, `remoteId`; `datasets`: `Dataset[]`
- **Result**: `RemoteDto`
- **Errors**: `sync.remoteNotFound`, `sync.invalidRemoteConfig` (`data.paths` `['/datasets']`)
- **Events**: `remotesChanged`
- **Example**: `setRemoteDatasets(remoteId` -> `invoke('set_remote_datasets', ...)`
- **Notes**: A non-empty subset of the datasets the remote's extension carries, in the engine's order.

### `remove_remote`

- **Since**: `0.4.0`
- **Params**: `remote_id`: `String`, `remoteId`
- **Result**: `void`
- **Errors**: `sync.remoteNotFound`
- **Events**: `remotesChanged`, `extensionProcessChanged`
- **Example**: `removeRemote(remoteId` -> `invoke('remove_remote', ...)`
- **Notes**: Forgets the remote, its sync state and keychain entries. What was synced stays.

### `extension_processes`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `ExtensionProcessDto[]`: `{ id, kind, state, restarts, message? }`, sorted by id
- **Errors**: none
- **Events**: none
- **Example**: `extensionProcesses: () => invoke('extension_processes')`
- **Notes**: The process of every Remote or Service extension that has one now; for a window that was not listening to `extensionProcessChanged`.

### `remote_call`

- **Since**: `0.4.0`
- **Params**: `extension_id`: `String`, `extensionId`; `remote_id`: `String`, `remoteId`; `method`: `String`; `params`: JSON object (`null` is `{}`)
- **Result**: The sidecar's answer, unchanged
- **Errors**: `extension.callNotAllowed` (a method outside the allow-list, or params that are not an object; the engine is not reached), `sync.remoteNotFound`, `extension.callFailed`, `extension.callTimeout`, `extension.notRunning`
- **Events**: none; a refresh may emit `remotesChanged` and `syncStateChanged`
- **Example**: `remoteCall(extensionId` -> `invoke('remote_call', ...)`
- **Notes**: Calls `engine.extension_call` with `params.remoteId` set. **Only `authorize`, `test`, `unlock`, `lock` and `status` are allowed**; every other method is refused here with `extension.callNotAllowed`, and the generic `extension_call` is not a command. Params and results can hold passphrases and tokens, so they are never logged.

### `oauth_providers`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `{ gdrive: bool, onedrive: bool, dropbox: bool }`
- **Errors**: none
- **Events**: none
- **Example**: `oauthProviders: () => invoke('oauth_providers')`
- **Notes**: Which providers this build has a client id for. **Booleans only, never the ids or secrets.** The window uses it to choose a Sign in button or the Advanced client-id field. See Host params.

### `remote_schema`

- **Since**: `0.4.0`
- **Params**: `extension_id`: `String`, `extensionId`
- **Result**: `{ instanceSchema, datasets?, maxInstances? }`: the `remote` section of the extension's manifest. `instanceSchema` is core's config-schema subset; `datasets` and `maxInstances` are left out when the manifest names none.
- **Errors**: `extension.notFound` (not installed), `extension.notRemote` (its kind is not `Remote`), `extension.invalidManifest` (the manifest cannot be read)
- **Events**: none
- **Example**: `remoteSchema: (extensionId) => invoke('remote_schema', { extensionId })`
- **Notes**: Read-only. The engine's extension list does not carry the manifest, so this reads `lapis-extension.json` from the folder the engine lists for the extension (`src-tauri/src/remote_schema.rs`, at most 1 MiB). The window uses it for the "Add cloud or folder" form; the engine checks every config against the same schema again.

### `open_external_url`

- **Since**: `0.4.0`
- **Params**: `url`: `String`
- **Result**: nothing; the browser is started and not waited for
- **Errors**: `url.invalid` (not `https://`, longer than 4096 bytes, or holding whitespace, quotes or control characters; nothing is started), `url.openFailed` (the OS opener could not start)
- **Events**: none
- **Example**: `openExternalUrl: (url) => invoke('open_external_url', { url })`
- **Notes**: Opens a sign-in address in the system browser, because `window.open` in the Tauri webview does not. Started with no shell: `explorer <url>` on Windows, `open` on macOS, `xdg-open` on Linux, the address as one argument (`src-tauri/src/open_url.rs`, modelled on `open_path.rs`). The validation is a pure function with tests.

## Host params

`src-tauri/src/host_params.rs` is the only place that builds and sends `set_extension_host_params`. It holds, per extension id, the whole params object; every send replaces the whole set (one engine call per id), so each extension's entry (`lapis-remote-store`, `lapis-discord`) is built in `host_params::build` without touching the others.

- **What is sent**: for `lapis-remote-store`, `{ oauthClients: { gdrive?, onedrive?, dropbox?: { clientId, clientSecret? } } }`. Only providers whose client id is set and non-empty are listed; `clientSecret` only when set and non-empty.
- **What is sent for Discord**: for `lapis-discord`, `{ launcherVisible, applicationId? }`, always, once the engine is open. `launcherVisible` is true while the main window is shown, not minimised and not hidden to the tray (`src-tauri/src/launcher_visible.rs`: the window is read on a 250 ms tick, a change must hold for 1 s before it is sent, and only a change is sent, by re-sending the whole `lapis-discord` params through `host_params`; the pure `decide` and `Tracker` have Rust tests). It is not an idle signal: no input or running-game tracking, the extension detects that itself. `applicationId` comes from the build-time variable `LAPIS_DISCORD_APP_ID` (read with `option_env!`; `.github/workflows/release.yml` passes it from a repository variable) and the key is left out when it is unset or empty. A game's own application id is a per-game setting, not a host param.
- **When**: once, from `setup` right after the engine opens (`host_params::send_after_open`), and always for `lapis-discord`; the remote store's entry only if at least one provider is set. The engine keeps them in memory only, so they are sent again on every launch.
- **From where**: build-time environment variables read with `option_env!`: `LAPIS_OAUTH_GDRIVE_CLIENT_ID` / `_SECRET`, `LAPIS_OAUTH_ONEDRIVE_CLIENT_ID` / `_SECRET`, `LAPIS_OAUTH_DROPBOX_CLIENT_ID` / `_SECRET`, `LAPIS_DISCORD_APP_ID`. `.github/workflows/release.yml` passes the ids from repository variables and the secrets from repository secrets; dev and fork builds leave them empty.
- **Never logged**: values (client ids, secrets and the Discord application id) do not appear in logs, errors, events or DTOs. A failed send logs the extension id and the error code only. `oauth_providers` reports booleans.
