# user_identity commands

The user identity (`src-tauri/src/commands/user_identity.rs`): one key per person, kept in the OS keychain, and the devices that hold it. Not the emulator's Steam identity (see [identity](identity.md)). Result shapes are core's DTOs as core serializes them, errors are core's `EngineError` (`{code, message, notices?, data?}`) unchanged, and every command also fails with the engine's startup error if the engine did not open. The adapter does not call these yet (the live adapter is the next phase of plan `p9-launcher-03-beta11-live`).

Calls that need an identity fail with `identity.none` when this device has none, and with `identity.revoked` after another device revoked it.

**Secrets.** The passphrase (`restore_identity`, `export_recovery_kit`), the recovery kit (the argument of the first, the result of the second), the join code and `joinKey` (the result of `begin_join`) and the typed code (`approve_join`) must never be logged, stored or copied into an error, an event or a URL. The commands hand them straight to the engine and keep nothing.

### `user_identity`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `IdentityState`: `{ state: "none" }` or `{ state: "ready", userId, fingerprint, createdAt, deviceId, devices: DeviceDto[] }`
- **Errors**: `identity.keychain`
- **Events**: none
- **Example**: ``invoke('user_identity')``
- **Notes**: Creates nothing. The keychain is read only when an identity is recorded.

### `create_identity`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `IdentityState`
- **Errors**: `identity.exists`, `identity.keychain` (nothing is written then)
- **Events**: `identityChanged`, `devicesChanged`
- **Example**: ``invoke('create_identity')``
- **Notes**: A new key in the keychain and this device's certificate.

### `begin_join`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `JoinRequestDto`: `{ requestId, deviceId, joinKey, code, name, os, createdAtMs, expiresAtMs }`
- **Errors**: `identity.exists`, `join.tooMany`, `identity.keychain`
- **Events**: none
- **Example**: ``invoke('begin_join')``
- **Notes**: Secret result: `code` appears only here, for the user to read off this screen. The request lives 15 minutes; at most 3 open requests of this device and 10 in all. Its one-time key is kept in the keychain.

### `complete_join`

- **Since**: `0.4.0`
- **Params**: `request_id`: `String`, `requestId`
- **Result**: `IdentityState`; `{ state: "none" }` while no grant has arrived
- **Errors**: `identity.exists`, `identity.joinExpired`, `identity.badGrant`, `identity.keychain`
- **Events**: `identityChanged`, `devicesChanged`
- **Example**: ``invoke('complete_join', { requestId })``
- **Notes**: The engine does this by itself when the grant syncs in; call it after a restart or to check.

### `reject_join`

- **Since**: `0.4.0`
- **Params**: `request_id`: `String`, `requestId`
- **Result**: `null`
- **Errors**: `identity.none`, `identity.revoked`, `identity.joinExpired`, `join.stale`
- **Events**: none
- **Example**: ``invoke('reject_join', { requestId })``
- **Notes**: "Not me" on a ready device. The joining device's `complete_join` is `identity.joinExpired` afterwards.

### `restore_identity`

- **Since**: `0.4.0`
- **Params**: `kit`: `String`, `kit` (the text form, or the bytes as base64url); `passphrase`: `String`, `passphrase`
- **Result**: `IdentityState`
- **Errors**: `identity.exists`, `identity.badKit` (a damaged kit and a wrong passphrase alike), `identity.keychain`
- **Events**: `identityChanged`, `devicesChanged`
- **Example**: ``invoke('restore_identity', { kit, passphrase })``
- **Notes**: Secrets: both arguments. Core decides which form `kit` is.

### `export_recovery_kit`

- **Since**: `0.4.0`
- **Params**: `passphrase`: `String`, `passphrase` (at least 12 characters)
- **Result**: `RecoveryKitDto`: `{ bytes, text }`, `bytes` as a base64url string
- **Errors**: `identity.none`, `identity.revoked`, `identity.weakPassphrase`, `identity.keychain`
- **Events**: none
- **Example**: ``invoke('export_recovery_kit', { passphrase })``
- **Notes**: Secrets: the argument and the whole result. The engine keeps nothing of them. Takes about a second.

### `join_requests`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `JoinRequestInfo[]`: `{ requestId, deviceId, name, os, createdAtMs, expiresAtMs }`, oldest first, without codes
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('join_requests')``
- **Notes**: The open requests of other devices. `joinRequested` announces each new one.

### `approve_join`

- **Since**: `0.4.0`
- **Params**: `request_id`: `String`, `requestId`; `code`: `String`, `code` (case, spaces and dashes are ignored)
- **Result**: `null`
- **Errors**: `identity.none`, `identity.revoked`, `identity.joinExpired`, `identity.badGrant`, `join.stale`, `join.codeMismatch` (first wrong code), `join.cancelled` with `data.reason: "codeMismatch"` (second; the request is gone), `join.tooMany`
- **Events**: `devicesChanged`, `identityChanged`
- **Example**: ``invoke('approve_join', { requestId, code })``
- **Notes**: Secret: `code`. Writes the new device's certificate and the grant.

### `set_store_identity`

- **Since**: `0.4.0`
- **Params**: `input`: `StoreIdentityInput`, `input` (`{ platform, userId, accountId? }`)
- **Result**: `null`
- **Errors**: `identity.invalid` (a `steam` `userId` that is not the Steam ID64 of a personal account), `saves.invalidIdentity` (unknown platform, or an id that cannot be part of a path)
- **Events**: none
- **Example**: ``invoke('set_store_identity', { input })``
- **Notes**: Reads `store_identity(platform)` and writes it with the new ids (`user_store_identity::merge`), so the display name is kept; an absent `accountId` clears the old one, except for `steam`, where it is derived from the Steam ID64. When there is none, one is built. These are the values behind `{StoreUserId}` and `{StoreAccountId}`; for `steam` the same record is the emulator's [identity](identity.md).
