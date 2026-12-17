# UserIdentityApi

The P9 user identity: who "you" are across your devices, for the welcome wizard. Source: `src/lib/user-identity-types.ts`; live: `adapter/tauri-user-identity.ts`; mock: `adapter/mock-user-identity.ts` (fixtures in `src/lib/mock/identity-fixtures.ts`; state in `stores/user-identity.svelte.ts`). Spec: contract `p9-identity-friends.md`. Not the emulator's Steam identity (`getIdentity`, `identity.svelte.ts`).

Live: every method rejects with `{code: 'identity.unavailable', message: 'This version of Lapis has no user identity yet.'}` until core P9-core-01 is wired. The store reads that code as "feature off": no wizard, no prompt, no Finish setup button.

Mock: `?identity=none|ready` (default `ready`, so existing previews are unchanged); `?join=expire` makes a join request run out (after 8 s, so a preview reaches the screen) instead of being approved.

### `userIdentity`

- **Since**: `0.4.0`
- **Signature**: `userIdentity(): Promise<IdentityState>`
- **Params**: none
- **Result**: `{state: 'none'}` or `{state: 'ready', userId, fingerprint, createdAt, deviceId, devices}`.
- **Errors**: Live: `identity.unavailable`.
- **Events**: None.
- **Live**: core `identity()`; no command yet, rejects with `identity.unavailable`.
- **Mock**: `none` or `ready` from the URL.
- **Notes**: Opening the engine never creates an identity.

### `createIdentity`

- **Since**: `0.4.0`
- **Signature**: `createIdentity(): Promise<IdentityState>`
- **Params**: none
- **Result**: The ready state.
- **Errors**: `identity.exists` when already ready.
- **Events**: `identityChanged`.
- **Live**: core `create_identity()`; not wired, `identity.unavailable`.
- **Mock**: Becomes ready with a fixture user id and two devices.
- **Notes**: Path "I'm new to Lapis".

### `beginJoin`

- **Since**: `0.4.0`
- **Signature**: `beginJoin(): Promise<JoinRequest>`
- **Params**: none
- **Result**: `{requestId, deviceId, joinKey, code, name, os, createdAtMs, expiresAtMs}`; `code` is `XXXXX-XXXXX`.
- **Errors**: `identity.exists`, `join.tooMany`.
- **Events**: `identityChanged` and `initialSyncComplete` once another device approves.
- **Live**: core `begin_join()`; not wired, `identity.unavailable`.
- **Mock**: A fixture code, expiry 15 minutes ahead. After 5 s the other device approves; `initialSyncComplete` follows for `identity`, `library`, `saves` and `friends`, 1 s apart. With `?join=expire` it is never approved.
- **Notes**: Only the joining device shows the code.

### `completeJoin`

- **Since**: `0.4.0`
- **Signature**: `completeJoin(requestId: string): Promise<IdentityState>`
- **Params**: `requestId`: the request from `beginJoin`.
- **Result**: The state; still `none` when no grant has arrived.
- **Errors**: `identity.joinExpired`, `identity.badGrant`, `join.stale`.
- **Events**: `identityChanged` when it completes.
- **Live**: core `complete_join(request_id)`; not wired, `identity.unavailable`.
- **Mock**: Throws `identity.joinExpired` once the request's time is up.
- **Notes**: The wizard calls it when the countdown reaches zero.

### `cancelJoin`

- **Since**: `0.4.0`
- **Signature**: `cancelJoin(requestId: string): Promise<void>`
- **Params**: `requestId`: the request to withdraw.
- **Result**: Nothing.
- **Errors**: None in the mock.
- **Events**: None.
- **Live**: core `reject_join(request_id)` on our own request; not wired, `identity.unavailable`.
- **Mock**: Forgets the request and stops the simulated approval.
- **Notes**: Also called when the wizard is closed while waiting.

### `restoreIdentity`

- **Since**: `0.4.0`
- **Signature**: `restoreIdentity(kit: string | number[], passphrase: string): Promise<IdentityState>`
- **Params**: `kit`: the text or the bytes; `passphrase`.
- **Result**: The ready state.
- **Errors**: `identity.badKit` (a wrong kit and a wrong passphrase look the same), `identity.exists`.
- **Events**: `identityChanged`.
- **Live**: core `restore_identity(kit, passphrase)`; not wired, `identity.unavailable`.
- **Mock**: Accepts the fixture kit text (any case, spaces and dashes ignored) with the fixture passphrase.
- **Notes**: The data arrives later by sync.

### `exportRecoveryKit`

- **Since**: `0.4.0`
- **Signature**: `exportRecoveryKit(passphrase: string): Promise<RecoveryKit>`
- **Params**: `passphrase`: at least 12 characters.
- **Result**: `{bytes, text}`.
- **Errors**: `identity.none`, `identity.weakPassphrase`.
- **Events**: None.
- **Live**: core `export_recovery_kit(passphrase)`; not wired, `identity.unavailable`.
- **Mock**: Returns the fixture kit.
- **Notes**: The wizard records the date in `localStorage` `lapis.recoveryKit`.

### `setProfileName`

- **Since**: `0.4.0`
- **Signature**: `setProfileName(displayName: string): Promise<void>`
- **Params**: `displayName`: 1 to 64 characters.
- **Result**: Nothing.
- **Errors**: `identity.none`, `profile.invalid` (mock).
- **Events**: None.
- **Live**: the displayName part of core `set_profile`; not wired, `identity.unavailable`.
- **Mock**: Remembered in memory.
- **Notes**: Called right after `createIdentity`.

### `setStoreId`

- **Since**: `0.4.0`
- **Signature**: `setStoreId(namespace: string, id: string): Promise<void>`
- **Params**: `namespace`: `steam`; `id`: the 32-bit account id as a decimal string.
- **Result**: Nothing.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `set_store_id(namespace, id)`; not wired, `identity.unavailable`.
- **Mock**: Remembered in memory, one per namespace.
- **Notes**: An existing non-generated Steam identity keeps its id; otherwise it is derived from the user id (`store-id.ts`).

### `setStoreIdentity`

- **Since**: `0.4.0`
- **Signature**: `setStoreIdentity(input: StoreIdentityInput): Promise<void>`
- **Params**: `input`: `{platform, userId, accountId?}`, the path values for save rules.
- **Result**: Nothing.
- **Errors**: `identity.none`.
- **Events**: None.
- **Live**: core `set_store_identity(StoreIdentity)`; not wired, `identity.unavailable`.
- **Mock**: Remembered in memory.
- **Notes**: Called once, after `setStoreId`.

### `initialSyncStatus`

- **Since**: `0.4.0`
- **Signature**: `initialSyncStatus(): Promise<InitialSyncStatus[]>`
- **Params**: none
- **Result**: `{dataset, done}` for `identity`, `library`, `saves` and `friends`.
- **Errors**: Live: `identity.unavailable`.
- **Events**: `initialSyncComplete` as each arrives.
- **Live**: core initial sync status; not wired, `identity.unavailable`.
- **Mock**: Which datasets the simulated approval has delivered so far.
- **Notes**: Read on entering the "Syncing your library…" screen.
