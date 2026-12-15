# p2p commands

Peer-to-peer (lapis-p2p extension): status, settings, pairing and friends. All take `State<P2pState>`; a missing host yields `p2p.daemon-unavailable`. TS types are in `src/lib/p2p-types.ts`. All errors are `EngineError { code, message }`; RPC failures from the daemon surface as `p2p.daemon-unavailable`, `p2p.timeout` or `p2p.rpc-error`.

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
- **Errors**: `p2p.not-installed` ("The lapis-p2p extension is not installed."); errors from `ensure_enableable` (extension trust/approval checks); engine errors from `extensions()` / `set_enabled`; `p2p.daemon-unavailable`.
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
- **Notes**: Waits up to 60 s for `v1.pair.accept`. New friends start as `restricted`; the launcher never sets or raises a role.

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
- **Notes**: Lists `v1.peers.list`; entries without a `deviceId` are dropped; a missing name falls back to the first 7 characters of the id.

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
