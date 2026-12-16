# p2p commands

Peer-to-peer (lapis-p2p extension): status, settings, pairing and friends. The "Add my device" commands (`p2p_device_*`, `p2p_devices`) are at the end. All take `State<P2pState>`; a missing host yields `p2p.daemon-unavailable`. TS types are in `src/lib/p2p-types.ts`. All errors are `EngineError { code, message }`; RPC failures from the daemon surface as `p2p.daemon-unavailable`, `p2p.timeout` or `p2p.rpc-error`.

### `p2p_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `P2pStatus` `{ state, detail, deviceId, deviceName, version, installed, enabled }`.
- **Errors**: none; if the engine did not open it returns state `unavailable` with detail "Lapis could not open its data folder." instead of failing.
- **Events**: none (state changes arrive as `p2p-event` `statusChanged`)
- **Example**: `p2pStatus: () => invoke('p2p_status')`
- **Notes**: Async; asks the host for the current supervisor status.

### `p2p_retry`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `P2pStatus` after the retry was requested.
- **Errors**: `p2p.daemon-unavailable` if there is no host.
- **Events**: `statusChanged` (from the supervisor as it restarts)
- **Example**: `p2pRetry: () => invoke('p2p_retry')`
- **Notes**: Asks the supervisor to retry starting the daemon; returns the status immediately, not once it is running.

### `p2p_set_enabled`

- **Since**: `0.3.0`
- **Params**: `enabled: bool` (`enabled`)
- **Result**: `void`
- **Errors**: `p2p.not-installed` ("The lapis-p2p extension is not installed."); errors from `ensure_enableable` (the extension has a problem); engine errors from `extensions()` / `set_enabled`; `p2p.daemon-unavailable`.
- **Events**: `statusChanged` (via reconcile)
- **Example**: `p2pSetEnabled: (enabled) => invoke('p2p_set_enabled', { enabled })`
- **Notes**: Enables or disables the `lapis-p2p` extension in the engine, then reconciles the host (starts or stops the daemon).

### `p2p_set_device_name`

- **Since**: `0.3.0`
- **Params**: `name: String` (`name`)
- **Result**: `void`
- **Errors**: `p2p.rpc-error` for a name outside 1-64 characters or containing control characters, or if the settings file cannot be saved; daemon RPC errors.
- **Events**: none
- **Example**: `p2pSetDeviceName: (name) => invoke('p2p_set_device_name', { name })`
- **Notes**: Saves the name to local settings (works while the daemon is stopped) and, if the daemon is running, sets `device.name` via `v1.config.set`.

### `p2p_forget_device`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `void`
- **Errors**: `p2p.daemon-unavailable` (no host); `p2p.running` ("Turn peer-to-peer off before forgetting this device."); `p2p.rpc-error` if the folder cannot be removed.
- **Events**: none
- **Example**: `p2pForgetDevice: () => invoke('p2p_forget_device')`
- **Notes**: Deletes this device's identity and friends (the p2p home folder). Only while the daemon is stopped. A missing folder is not an error. Runs synchronous file removal inside the async command.

### `p2p_pair_start`

- **Since**: `0.3.0`
- **Params**: `mode: String` (`mode`): `"code"` or `"invite"`.
- **Result**: `PairingInfo` `{ sessionId, mode, code, uri, expiresAt }` (`expiresAt` RFC 3339).
- **Errors**: `p2p.rpc-error` ("Pairing is by code or invite.") for any other mode; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: later `pairing` (`ok`, `message`) and `friendsChanged` when the other side completes
- **Example**: `p2pPairStart: (mode) => invoke('p2p_pair_start', { mode })`
- **Notes**: Calls `v1.pair.start`. Fields the daemon omits come back as `null` (strings default to empty).

### `p2p_pair_accept`

- **Since**: `0.3.0`
- **Params**: `code_or_uri: String` (`codeOrUri`), `name: Option<String>` (`name`, optional friend name; blank is ignored).
- **Result**: `Friend` `{ deviceId, name, role, state, transport, rttMillis }`.
- **Errors**: `p2p.wrong-code` ("That code or link did not work.") when the daemon reports auth failure (-32004); `p2p.rpc-error` for a bad name or an undescribed friend; `p2p.daemon-unavailable`; `p2p.timeout`.
- **Events**: `friendsChanged` / `pairing` as the daemon reports completion
- **Example**: `p2pPairAccept: (codeOrUri, name) => invoke('p2p_pair_accept', { codeOrUri, name })`
- **Notes**: Waits up to 60 s for `v1.pair.accept`. New friends start as `restricted` and stay so: only the device flow (`device_pairing.rs`) ever sends a role.

### `p2p_pair_cancel`

- **Since**: `0.3.0`
- **Params**: `session_id: String` (`sessionId`)
- **Result**: `void`
- **Errors**: `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: none
- **Example**: `p2pPairCancel: (sessionId) => invoke('p2p_pair_cancel', { sessionId })`
- **Notes**: Ends a pairing session started by `p2p_pair_start`.

### `p2p_friends`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `Friend[]`.
- **Errors**: `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: none (changes arrive as `friendsChanged`)
- **Example**: `p2pFriends: () => invoke('p2p_friends')`
- **Notes**: Lists the `restricted` peers of `v1.peers.list` only (friends); the user's own devices (`full` or `admin`) are `p2p_devices`. Entries without a `deviceId` are dropped; a missing name falls back to the first 7 characters of the id.

### `p2p_rename_friend`

- **Since**: `0.3.0`
- **Params**: `device_id: String` (`deviceId`), `name: String` (`name`)
- **Result**: `void`
- **Errors**: `p2p.not-friend` ("That is not a paired device.") for an invalid id; `p2p.rpc-error` for a bad name (1-64 chars, no control characters); daemon RPC errors.
- **Events**: none
- **Example**: `p2pRenameFriend: (deviceId, name) => invoke('p2p_rename_friend', { deviceId, name })`
- **Notes**: Calls `v1.peer.set` with the new name.

### `p2p_remove_friend`

- **Since**: `0.3.0`
- **Params**: `device_id: String` (`deviceId`)
- **Result**: `void`
- **Errors**: `p2p.not-friend`; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `outgoingChanged` / `friendsChanged` (via the daemon watcher)
- **Example**: `p2pRemoveFriend: (deviceId) => invoke('p2p_remove_friend', { deviceId })`
- **Notes**: Removes the paired device and also drops them from every outgoing share and offer record, under the shares lock.

### `p2p_device_pair_start`

- **Since**: `0.4.0`
- **Params**: `mode: String` (`mode`): `"code"` or `"invite"`.
- **Result**: `PairingInfo`, with the code shown as `D-<daemon code>` and the link with `kind=device` added (`lapis://pair?v=1&id=...&kind=device`). The daemon invite is unchanged; the marker is the launcher's.
- **Errors**: `p2p.rpc-error` for any other mode or if the session cannot be saved; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: later `pairing` and `friendsChanged` when the other device completes
- **Example**: `p2pDevicePairStart: (mode) => invoke('p2p_device_pair_start', { mode })`
- **Notes**: Calls `v1.pair.start` and records the session in `launcher/p2p/device-pairing.json` (`{sessionId: {startedAt, expiresAt}}`, written atomically, expired entries dropped on read). On `pair.succeeded` for a recorded session this device promotes the other one to `full`; any other session (friends) is never promoted. The record is dropped on cancel, failure or success.

### `p2p_device_pair_accept`

- **Since**: `0.4.0`
- **Params**: `code_or_uri: String` (`codeOrUri`), `name: Option<String>` (`name`, optional; blank is ignored).
- **Result**: `DeviceLinkResult` `{ device: Friend, promoted: bool, syncExtension: "missing" | "ready" }`.
- **Errors**: `p2p.notADeviceCode` ("This is a friend code. To add a friend, use the Friends view.") for a code without the device marker, before the daemon is asked; `p2p.wrong-code`; `p2p.timeout`; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `friendsChanged`
- **Example**: `p2pDevicePairAccept: (codeOrUri, name) => invoke('p2p_device_pair_accept', { codeOrUri, name })`
- **Notes**: Strips the marker, accepts through `v1.pair.accept`, then promotes the other device to `full` (`v1.peer.role {peer, role}`; `v1.peer.set` only renames) and keeps the daemon's remote name as its name. If the promotion fails the peer stays `restricted`, is remembered as unfinished and `promoted` is `false`. `syncExtension` is `"missing"` when `lapis-p2p-sync` is not installed (linking still works). The extension is pointed at the daemon (`daemon.controlAddress` through `set_extension_config`, only when it differs) whenever the daemon starts or reconnects and on every link, so a moved pipe or socket heals itself. The first successful link adds its remote "My devices" once (`maxInstances` is 1; `sync.notARemote` for a second add is taken as already present).

### `p2p_device_pair_cancel`

- **Since**: `0.4.0`
- **Params**: `session_id: String` (`sessionId`)
- **Result**: `void`
- **Errors**: `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: none
- **Example**: `p2pDevicePairCancel: (sessionId) => invoke('p2p_device_pair_cancel', { sessionId })`
- **Notes**: Drops the recorded device session, then ends it with `v1.pair.cancel`. The record is dropped even if the daemon call fails.

### `p2p_device_finish_linking`

- **Since**: `0.4.0`
- **Params**: `device_id: String` (`deviceId`)
- **Result**: `DeviceLinkResult` (as `p2p_device_pair_accept`).
- **Errors**: `p2p.notADevicePair` ("That device was not paired as one of yours.") for any id not listed as unfinished; `p2p.not-friend`; `p2p.rpc-error` if the promotion fails again (the device stays unfinished); `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `friendsChanged`
- **Example**: `p2pDeviceFinishLinking: (deviceId) => invoke('p2p_device_finish_linking', { deviceId })`
- **Notes**: Retries the promotion only for a device that paired as one and whose promotion failed. A friend, or any other peer, is refused.

### `p2p_devices`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `P2pDevice[]`: `Friend` plus `linking: bool`. Peers with role `full` or `admin`, then the unfinished ones (`linking: true`, role still `restricted`).
- **Errors**: `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: none (changes arrive as `friendsChanged`)
- **Example**: `p2pDevices: () => invoke('p2p_devices')`
- **Notes**: The counterpart of `p2p_friends`, which lists the `restricted` peers.

### `p2p_device_unlink`

- **Since**: `0.4.0`
- **Params**: `device_id: String` (`deviceId`)
- **Result**: `void`
- **Errors**: `p2p.not-friend` for an invalid id; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `friendsChanged`
- **Example**: `p2pDeviceUnlink: (deviceId) => invoke('p2p_device_unlink', { deviceId })`
- **Notes**: Stops syncing but stays friends: sends role `restricted` through `v1.peer.role` (a demotion, which only lowers access) and clears an unfinished mark.

### `p2p_device_remove`

- **Since**: `0.4.0`
- **Params**: `device_id: String` (`deviceId`), `engine_device_id: Option<String>` (`engineDeviceId`).
- **Result**: `void`
- **Errors**: `p2p.notADevicePair` for a peer that is not `full`/`admin` and not listed as unfinished (refused before the daemon is asked), or an unusable engine id; engine errors from `forget_device`; `p2p.daemon-unavailable`; daemon RPC errors.
- **Events**: `friendsChanged`, `outgoingChanged`
- **Example**: `p2pDeviceRemove: (deviceId, engineDeviceId) => invoke('p2p_device_remove', { deviceId, engineDeviceId })`
- **Notes**: Unpairs the daemon peer (`v1.peers.remove`, and drops it from every share like `p2p_remove_friend`), then, when `engineDeviceId` is given, calls the engine's `forget_device`. Take the engine id from `p2p_device_members`. Removing any peer as a friend (`p2p_remove_friend`) also clears its unfinished mark, as does pairing it again as a friend, so a friend pairing never leaves a promotable id behind.

### `p2p_device_members`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `DeviceMember[]`: `{ deviceId, name?, role?, online?, engineDeviceId?, lastPullAt?, headSeq?, state? }`.
- **Errors**: engine errors from the call; 
- **Events**: none
- **Example**: `p2pDeviceMembers: () => invoke('p2p_device_members')`
- **Notes**: Calls `x.members` of the `lapis-p2p-sync` remote with the engine's `extension_call`, from Rust only: no generic extension call is a command. `[]` when the extension or its remote is absent. Maps engine device ids to daemon peers.

### `p2p_device_sync_repair`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `"missing" | "ready"`: whether `lapis-p2p-sync` is installed.
- **Errors**: `p2p.daemon-unavailable` when the pairing service is not running.
- **Events**: none
- **Example**: `p2pDeviceSyncRepair: () => invoke('p2p_device_sync_repair')`
- **Notes**: The "Repair" button of the device remote (status code `remote.daemon-not-configured`). Sets `daemon.controlAddress` of `lapis-p2p-sync` again from `daemon.json` (only when it differs; a no-op while the daemon is not running) and adds the remote "My devices" if it is missing. It is the same setup the daemon start and the first link run, so there is never a manual form.
