# user_identity commands

The user identity (`src-tauri/src/commands/user_identity.rs`): one key per install, kept in the OS keychain. Not the emulator's Steam identity (see [identity](identity.md)). Result shapes are core's DTOs as core serializes them, errors are core's `EngineError` (`{code, message, notices?, data?}`) unchanged, and every command also fails with the engine's startup error if the engine did not open.

Calls that need an identity fail with `identity.none` when this device has none.

### `user_identity`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `IdentityState`: `{ state: "none" }` or `{ state: "ready", userId, fingerprint, createdAt, deviceId }`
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

### `set_store_identity`

- **Since**: `0.4.0`
- **Params**: `input`: `StoreIdentityInput`, `input` (`{ platform, userId, accountId? }`)
- **Result**: `null`
- **Errors**: `identity.invalid` (a `steam` `userId` that is not the Steam ID64 of a personal account), `saves.invalidIdentity` (unknown platform, or an id that cannot be part of a path)
- **Events**: none
- **Example**: ``invoke('set_store_identity', { input })``
- **Notes**: Reads `store_identity(platform)` and writes it with the new ids (`user_store_identity::merge`), so the display name is kept; an absent `accountId` clears the old one, except for `steam`, where it is derived from the Steam ID64. When there is none, one is built. These are the values behind `{StoreUserId}` and `{StoreAccountId}`; for `steam` the same record is the emulator's [identity](identity.md).
