# UserIdentityApi

The P9 user identity: who "you" are across your devices, for the welcome wizard. Source: `src/lib/user-identity-types.ts`; live: `adapter/tauri-user-identity.ts`; mock: `adapter/mock-user-identity.ts` (fixtures in `src/lib/mock/identity-fixtures.ts`; state in `stores/user-identity.svelte.ts`). Spec: contract `p9-identity-friends.md`. Not the emulator's Steam identity (`getIdentity`, `identity.svelte.ts`).

Live: one command per method (`commands/user_identity.rs`, and `my_documents`, `set_profile`, `sync_status`). `setStoreId`, `storeIds`, `planStoreIdMigration` and `migrateStoreId` invoke nothing and reject `{code: 'lapis.needsCore', data: {needs: '0.1.0-beta.12'}}` until that core pin (`core-gate.ts`). A kit's bytes cross the bridge as base64url (`base64url.ts`). `identity.unavailable` is no longer answered; the store would still read it as "feature off".

Mock: `?identity=none|ready` (default `ready`, so existing previews are unchanged); `?join=expire` makes a join request run out (after 8 s, so a preview reaches the screen) instead of being approved. On a ready identity `?join=incoming` makes a device ("Steam Deck", SteamOS) ask to join 2 s after load, and `?join=incoming-expire` does the same with an 8 s life; the code to type is `K7QMZ-3XR5T`. `?legacy-store=1` gives this device a different Steam id than the user's, so a join has saves to move (a running game blocks the first try); `?legacy-store=fail` makes one game fail at its rename once. `?core=beta11` refuses the calls that need core beta.12 with `lapis.needsCore`, as live does (it covers the friends calls too). The approve and migration halves live in `adapter/mock-join-approval.ts` and `adapter/mock-store-migration.ts`; their state is in `stores/join-approval.svelte.ts` and `stores/store-id-migration.svelte.ts`.

Join markers (`join-resume.ts`, in `localStorage`; never the code or `joinKey`): `beginJoin` stores `{requestId, expiresAtMs}` under `lapis.p9.joinPending`, dropped on cancel, expiry or ready. A ready identity that came from a join stores `{userId}` under `lapis.p9.joinSettling` until the store ids have been compared. After a restart with no identity, `completeJoin` is tried once for an unexpired request; anything but ready drops it and reopens the wizard on the join path.

### `userIdentity`

- **Since**: `0.4.0`
- **Signature**: `userIdentity(): Promise<IdentityState>`
- **Params**: none
- **Result**: `{state: 'none'}` or `{state: 'ready', userId, fingerprint, createdAt, deviceId, devices}`.
- **Errors**: Engine errors.
- **Events**: None.
- **Live**: `user_identity` `{}` (core `identity()`); null device times are left out.
- **Mock**: `none` or `ready` from the URL.
- **Notes**: Opening the engine never creates an identity.

### `createIdentity`

- **Since**: `0.4.0`
- **Signature**: `createIdentity(): Promise<IdentityState>`
- **Params**: none
- **Result**: The ready state.
- **Errors**: `identity.exists` when already ready.
- **Events**: `identityChanged`.
- **Live**: `create_identity` `{}`.
- **Mock**: Becomes ready with a fixture user id and two devices.
- **Notes**: Path "I'm new to Lapis".

### `beginJoin`

- **Since**: `0.4.0`
- **Signature**: `beginJoin(): Promise<JoinRequest>`
- **Params**: none
- **Result**: `{requestId, deviceId, joinKey, code, name, os, createdAtMs, expiresAtMs}`; `code` is `XXXXX-XXXXX`.
- **Errors**: `identity.exists`, `join.tooMany`.
- **Events**: `identityChanged` and `initialSyncComplete` once another device approves.
- **Live**: `begin_join` `{}`.
- **Mock**: A fixture code, expiry 15 minutes ahead. After 5 s the other device approves; `initialSyncComplete` follows for `identity`, `library`, `saves` and `friends`, 1 s apart. With `?join=expire` it is never approved.
- **Notes**: Only the joining device shows the code.

### `completeJoin`

- **Since**: `0.4.0`
- **Signature**: `completeJoin(requestId: string): Promise<IdentityState>`
- **Params**: `requestId`: the request from `beginJoin`.
- **Result**: The state; still `none` when no grant has arrived.
- **Errors**: `identity.joinExpired`, `identity.badGrant`, `join.stale`.
- **Events**: `identityChanged` when it completes.
- **Live**: `complete_join` `{requestId}`.
- **Mock**: Throws `identity.joinExpired` once the request's time is up.
- **Notes**: The wizard calls it when the countdown reaches zero.

### `cancelJoin`

- **Since**: `0.4.0`
- **Signature**: `cancelJoin(requestId: string): Promise<void>`
- **Params**: `requestId`: the request to withdraw.
- **Result**: Nothing.
- **Errors**: None in the mock.
- **Events**: None.
- **Live**: `reject_join` `{requestId}` on our own request.
- **Mock**: Forgets the request and stops the simulated approval.
- **Notes**: Also called when the wizard is closed while waiting.

### `restoreIdentity`

- **Since**: `0.4.0`
- **Signature**: `restoreIdentity(kit: string | number[], passphrase: string): Promise<IdentityState>`
- **Params**: `kit`: the text or the bytes; `passphrase`.
- **Result**: The ready state.
- **Errors**: `identity.badKit` (a wrong kit and a wrong passphrase look the same), `identity.exists`.
- **Events**: `identityChanged`.
- **Live**: `restore_identity` `{kit, passphrase}`; a byte kit is sent as base64url.
- **Mock**: Accepts the fixture kit text (any case, spaces and dashes ignored) with the fixture passphrase.
- **Notes**: The data arrives later by sync.

### `exportRecoveryKit`

- **Since**: `0.4.0`
- **Signature**: `exportRecoveryKit(passphrase: string): Promise<RecoveryKit>`
- **Params**: `passphrase`: at least 12 characters.
- **Result**: `{bytes, text}`.
- **Errors**: `identity.none`, `identity.weakPassphrase`.
- **Events**: None.
- **Live**: `export_recovery_kit` `{passphrase}`; the base64url `bytes` are decoded to `number[]`.
- **Mock**: Returns the fixture kit.
- **Notes**: The wizard records the date in host settings, key `identity.recoveryKitMadeAt` (an ISO string; see `host-settings-api.md`). A failure to save the date does not fail the kit.

### `setProfileName`

- **Since**: `0.4.0`
- **Signature**: `setProfileName(displayName: string): Promise<void>`
- **Params**: `displayName`: 1 to 64 characters.
- **Result**: Nothing.
- **Errors**: `identity.none`, `profile.invalid` (mock).
- **Events**: None.
- **Live**: `my_documents`, then `set_profile` `{input: {displayName, statusText, accent}}` with the current status text and accent, because `set_profile` replaces the profile.
- **Mock**: Remembered in memory.
- **Notes**: Called right after `createIdentity`.

### `setStoreId`

- **Since**: `0.4.0`
- **Signature**: `setStoreId(namespace: string, id: string): Promise<void>`
- **Params**: `namespace`: `steam`; `id`: the 32-bit account id as a decimal string.
- **Result**: Nothing.
- **Errors**: `identity.none`. Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Remembered in memory, one per namespace.
- **Notes**: An existing non-generated Steam identity keeps its id; otherwise it is derived from the user id (`store-id.ts`).

### `setStoreIdentity`

- **Since**: `0.4.0`
- **Signature**: `setStoreIdentity(input: StoreIdentityInput): Promise<void>`
- **Params**: `input`: `{platform, userId, accountId?}`, the path values for save rules.
- **Result**: Nothing.
- **Errors**: `identity.none` (mock). Live: `identity.invalid` (a `steam` `userId` that is not the Steam ID64 of a personal account; an absent `accountId` is derived from it), `saves.invalidIdentity`.
- **Events**: None.
- **Live**: `set_store_identity` `{input}`.
- **Mock**: Remembered in memory.
- **Notes**: Called once, after `setStoreId`.

### `initialSyncStatus`

- **Since**: `0.4.0`
- **Signature**: `initialSyncStatus(): Promise<InitialSyncStatus[]>`
- **Params**: none
- **Result**: `{dataset, done}` for `identity`, `library` and `saves`; the mock also has `friends`.
- **Errors**: Engine errors.
- **Events**: `initialSyncComplete` as each arrives.
- **Live**: `sync_status` `{}`, from `initialPullDone`: `identity`, `library` and `saves` only (core has no friends dataset).
- **Mock**: Which datasets the simulated approval has delivered so far.
- **Notes**: Read on entering the "Syncing your library…" screen.

### `approveJoin`

- **Since**: `0.4.0`
- **Signature**: `approveJoin(requestId: string, code: string): Promise<void>`
- **Params**: `requestId`: from `joinRequests` or the `joinRequested` event; `code`: what the user typed, the code shown on the joining device.
- **Result**: Nothing; the other device joins.
- **Errors**: `join.codeMismatch` (the first wrong code), `join.cancelled` with `data: {reason: "codeMismatch"}` (the second; the request is gone), `join.stale` (unknown, rejected or used, and a third try), `identity.joinExpired`, `identity.none`. The launcher keeps no attempt counter: it maps each code to its text and closes the dialog on `join.cancelled`, `join.stale`, `identity.joinExpired` and `identity.none`.
- **Events**: None here; the joining device receives `identityChanged`.
- **Live**: `approve_join` `{requestId, code}`.
- **Mock**: Compares the code with `K7QMZ-3XR5T` ignoring case, spaces and dashes. A wrong code throws `join.codeMismatch`; a second wrong code cancels the request with `join.cancelled`; later calls throw `join.stale`. Past expiry it throws `identity.joinExpired`. Try `?join=incoming` or `?join=incoming-expire`.
- **Notes**: Never called without a click on Approve.

### `rejectJoin`

- **Since**: `0.4.0`
- **Signature**: `rejectJoin(requestId: string): Promise<void>`
- **Params**: `requestId`: the request the user did not start ("Not me").
- **Result**: Nothing.
- **Errors**: None in the mock.
- **Events**: None.
- **Live**: `reject_join` `{requestId}`.
- **Mock**: Deletes the open request.
- **Notes**: Not the same call as `cancelJoin`, which withdraws this device's own request.

### `joinRequests`

- **Since**: `0.4.0`
- **Signature**: `joinRequests(): Promise<JoinRequestSummary[]>`
- **Params**: none
- **Result**: `{requestId, deviceId, name, os, createdAtMs, expiresAtMs}` per open request (epoch ms); never a code.
- **Errors**: Engine errors.
- **Events**: `joinRequested` when a new one arrives.
- **Live**: `join_requests` `{}`.
- **Mock**: The open, unexpired requests; empty unless the identity is ready.
- **Notes**: Read on start and on `identityChanged`.

### `storeIds`

- **Since**: `0.4.0`
- **Signature**: `storeIds(): Promise<UserStoreIds>`
- **Params**: none
- **Result**: `{storeIds: StoreIdEntry[], storeIdentities: StoreIdentityInput[]}`: the user's synced store ids and the per-user path values.
- **Errors**: Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: After a join, the fixture user's Steam account id and Steam ID 64 (derived from the fixture user id); before one, what this device stored.
- **Notes**: Compared with the emulator's Steam id after a join, once the `identity` dataset has arrived. Re-read on `identityChanged`.

### `planStoreIdMigration`

- **Since**: `0.4.0`
- **Signature**: `planStoreIdMigration(namespace: string, oldId: string, newId: string): Promise<MigrationPlan>`
- **Params**: `namespace`: `steam`; `oldId`: this device's account id; `newId`: the user's.
- **Result**: `{namespace, old, new, games: [{gameId, directories: [{from, to}]}], embedded: [{gameId, certainty: 'known' | 'likely'}]}`. An empty `games` means nothing moves and the join adopts the user's id silently.
- **Errors**: Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Empty unless `?legacy-store=1|fail`, then three of the library's real games, the first `known` and the second `likely` embedded.
- **Notes**: `known` games say their saves may not load after the change.

### `migrateStoreId`

- **Since**: `0.4.0`
- **Signature**: `migrateStoreId(namespace: string, oldId: string, newId: string): Promise<MigrationReport>`
- **Params**: As `planStoreIdMigration`.
- **Result**: `{namespace, old, new, complete, games: [{gameId, step, snapshotId?, renamed, error?}]}`; `step` is `pending`, `snapshot`, `rename`, `marked`, `done` or `failed`.
- **Errors**: `migration.gameRunning` (`data.gameIds`), `migration.failed` (`data.report`). Live: `lapis.needsCore`.
- **Events**: `storeIdMigrationProgress` per game and step.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: With `?legacy-store=1` the first call throws `migration.gameRunning` for one game; the next migrates (about 400 ms per step). With `?legacy-store=fail` one game fails at `rename` the first time (`migration.failed` carries the report, the others stay done); the repeat call resumes and succeeds.
- **Notes**: A repeat call resumes, so "Try again" and "Retry" are the same call. The launcher sets the store identity and the emulator's Steam id only after it completes.

