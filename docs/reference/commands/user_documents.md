# user_documents commands

The signed documents (`src-tauri/src/commands/user_documents.rs`): this user's profile, avatar and identity settings, what a friend published, and accepting a friend's new key. Result shapes are core's DTOs as core serializes them, errors are core's `EngineError` (`{code, message, notices?, data?}`) unchanged, and every command also fails with the engine's startup error if the engine did not open. Every command needs a ready identity and fails with `identity.none` or `identity.revoked` without one. The adapter does not call these yet (the live adapter is the next phase of plan `p9-launcher-03-beta11-live`).

### `my_documents`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `MyDocuments`: `{ profile, presence, stats, publishedAtMs }`; `profile`, `presence` and `publishedAtMs` are `null` until there is one
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('my_documents')``
- **Notes**: What this user publishes about themselves.

### `set_profile`

- **Since**: `0.4.0`
- **Params**: `input`: `ProfileInput`, `input` (`{ displayName, statusText?, accent? }`)
- **Result**: the profile as published (`ProfileDto`)
- **Errors**: `identity.none`, `identity.revoked`, `document.invalid` (`data.paths`), `document.tooLarge`
- **Events**: none
- **Example**: ``invoke('set_profile', { input })``
- **Notes**: An absent `statusText` or `accent` clears it; the avatar, store ids and relay settings are kept.

### `set_avatar`

- **Since**: `0.4.0`
- **Params**: `bytes`: `Vec<u8>`, `bytes` (a PNG or still WebP, at most 256 KiB and 512 by 512)
- **Result**: `AvatarDto`: `{ hash, format, size, width, height }`
- **Errors**: `identity.none`, `identity.revoked`, `avatar.invalid` (`data.reason`), `document.invalid` (no profile yet), `document.tooLarge`
- **Events**: none
- **Example**: ``invoke('set_avatar', { bytes })``
- **Notes**: Set a profile first. A refused image writes nothing.

### `clear_avatar`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `null`
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('clear_avatar')``
- **Notes**: Publishes the profile without an avatar.

### `avatar`

- **Since**: `0.4.0`
- **Params**: `hash`: `String`, `hash`
- **Result**: the image as raw bytes (`ArrayBuffer`)
- **Errors**: `identity.none`, `identity.revoked`, `avatar.unknown`
- **Events**: none
- **Example**: ``invoke('avatar', { hash })``
- **Notes**: Serves only avatars, the user's own or a friend's, never another blob. `avatar.unknown` also while the bytes have not arrived.

### `identity_settings`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `IdentitySettings`: `{ deviceVisibility: "type" | "name" | "hidden", relay: { profile, stats } }`
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('identity_settings')``
- **Notes**: The defaults until changed; reading writes nothing.

### `set_identity_settings`

- **Since**: `0.4.0`
- **Params**: `input`: `IdentitySettingsInput`, `input` (`{ deviceVisibility?, relay? }`)
- **Result**: `IdentitySettings` in force afterwards
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('set_identity_settings', { input })``
- **Notes**: A member left out keeps its value.

### `friend_documents`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`
- **Result**: `FriendDocuments`: `{ profile, presence, stats, updatedAtMs, viaRelay }`, a part not received is `null`
- **Errors**: `identity.none`, `identity.revoked`, `friends.unknown`
- **Events**: none
- **Example**: ``invoke('friend_documents', { userId })``
- **Notes**: Cached copies; `friendDocumentsChanged` says when to read again. `presence.state` does not say the friend is online now.

### `accept_rotation`

- **Since**: `0.4.0`
- **Params**: `old_user_id`: `String`, `oldUserId`; `new_user_id`: `String`, `newUserId` (the one the user was shown)
- **Result**: `null`
- **Errors**: `identity.none`, `identity.revoked`, `friends.unknown` (no rotation pending), `friends.rotationMismatch` (a newer statement names another key; nothing changes)
- **Events**: `friendRotated`
- **Example**: ``invoke('accept_rotation', { oldUserId, newUserId })``
- **Notes**: The friend is known by `newUserId` from then on.
