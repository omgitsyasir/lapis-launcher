# Friends commands

`src-tauri/src/commands/friends.rs`. Thin wrappers on the engine (core 0.1.0-beta.12). Invite text and payloads are secrets and are never logged. `friend_documents` is in [user_documents.md](user_documents.md).

### `friends`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `FriendDto[]`: `{userId, fingerprint, state, nickname?, displayName?, avatarHash?, online, lastSeenMs?, inGame?, addedAtMs, devices: [{deviceId, transportIds, direct}]}`
- **Errors**: `identity.none`, `identity.revoked`
- **Events**: none
- **Example**: ``invoke('friends')``
- **Notes**: Passes through to the engine.

### `create_invite`

- **Since**: `0.4.0`
- **Params**: `ttl_seconds`: `u32`, `ttlSeconds`, 60 to 604800
- **Result**: `{inviteId, payload, text, expiresAtMs}`
- **Errors**: `invite.invalid`, `friends.noTransport`, `friends.transportFailed`, `identity.none`
- **Events**: none
- **Example**: ``invoke('create_invite', { ttlSeconds })``
- **Notes**: Passes through to the engine.

### `invites`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `{inviteId, createdAtMs, expiresAtMs}[]`, oldest first
- **Errors**: `identity.none`
- **Events**: none
- **Example**: ``invoke('invites')``
- **Notes**: Passes through to the engine.

### `cancel_invite`

- **Since**: `0.4.0`
- **Params**: `invite_id`: `String`, `inviteId`
- **Result**: nothing
- **Errors**: `identity.none`
- **Events**: none
- **Example**: ``invoke('cancel_invite', { inviteId })``
- **Notes**: Passes through to the engine.

### `accept_invite`

- **Since**: `0.4.0`
- **Params**: `invite`: `String`, the link text or the payload
- **Result**: the inviter's user id
- **Errors**: `invite.expired`, `invite.used`, `invite.invalid`, `friends.blocked`, `friends.noTransport`, `friends.transportFailed`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('accept_invite', { invite })``
- **Notes**: Passes through to the engine.

### `accept_friend`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`
- **Result**: nothing
- **Errors**: `friends.unknown`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('accept_friend', { userId })``
- **Notes**: Passes through to the engine.

### `remove_friend`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`
- **Result**: nothing
- **Errors**: `friends.unknown`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('remove_friend', { userId })``
- **Notes**: Passes through to the engine.

### `block_friend`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`
- **Result**: nothing
- **Errors**: `friends.unknown`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('block_friend', { userId })``
- **Notes**: Passes through to the engine.

### `unblock_friend`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`
- **Result**: nothing
- **Errors**: `friends.unknown`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('unblock_friend', { userId })``
- **Notes**: Passes through to the engine.

### `set_friend_nickname`

- **Since**: `0.4.0`
- **Params**: `user_id`: `String`, `userId`; `nickname`: `Option<String>`, `null` clears it
- **Result**: nothing
- **Errors**: `friends.unknown`, `document.invalid`, `identity.none`
- **Events**: `friendChanged`
- **Example**: ``invoke('set_friend_nickname', { userId, nickname })``
- **Notes**: Passes through to the engine.

### `friend_settings`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `{toastsInGame}`
- **Errors**: none of its own
- **Events**: none
- **Example**: ``invoke('friend_settings')``
- **Notes**: Passes through to the engine.

### `set_friend_settings`

- **Since**: `0.4.0`
- **Params**: `input`: `FriendSettingsInput`, `{toastsInGame?}`
- **Result**: `{toastsInGame}`
- **Errors**: none of its own
- **Events**: none
- **Example**: ``invoke('set_friend_settings', { input })``
- **Notes**: Passes through to the engine.
