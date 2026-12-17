# UserIdentityApi

The P9 user identity of this install, for the welcome wizard. Source: `src/lib/user-identity-types.ts`; live: `adapter/tauri-user-identity.ts`; mock: `adapter/mock-user-identity.ts` (fixtures in `src/lib/mock/identity-fixtures.ts`; state in `stores/user-identity.svelte.ts`). Spec: contract `p9-identity-friends.md`. Not the emulator's Steam identity (`getIdentity`, `identity.svelte.ts`).

Live: one command per method (`commands/user_identity.rs`, and `my_documents`, `set_profile`). `setStoreId`, `storeIds`, `planStoreIdMigration` and `migrateStoreId` invoke nothing and reject `{code: 'lapis.needsCore', data: {needs: '0.1.0-beta.12'}}` (`core-gate.ts`); the window calls none of them.

Mock: `?identity=none|ready` (default `ready`, so existing previews are unchanged). `?core=beta11` refuses the calls that need core beta.12 with `lapis.needsCore`, as live does (it covers the friends calls too). The store-id mock is `adapter/mock-store-migration.ts` (`?legacy-store=1|fail`), which no screen reads.

### `userIdentity`

- **Since**: `0.4.0`
- **Signature**: `userIdentity(): Promise<IdentityState>`
- **Params**: none
- **Result**: `{state: 'none'}` or `{state: 'ready', userId, fingerprint, createdAt, deviceId}`.
- **Errors**: Engine errors.
- **Events**: None.
- **Live**: `user_identity` `{}` (core `identity()`); null fields are left out.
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
- **Mock**: Becomes ready with a fixture user id.
- **Notes**: The wizard's first step.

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
- **Notes**: The window does not call it.

### `setStoreIdentity`

- **Since**: `0.4.0`
- **Signature**: `setStoreIdentity(input: StoreIdentityInput): Promise<void>`
- **Params**: `input`: `{platform, userId, accountId?}`, the path values for save rules.
- **Result**: Nothing.
- **Errors**: `identity.none` (mock). Live: `identity.invalid` (a `steam` `userId` that is not the Steam ID64 of a personal account; an absent `accountId` is derived from it), `saves.invalidIdentity`.
- **Events**: None.
- **Live**: `set_store_identity` `{input}`.
- **Mock**: Remembered in memory.
- **Notes**: The window does not call it; the engine side keeps the store identity in step with the emulator's Steam identity.

### `storeIds`

- **Since**: `0.4.0`
- **Signature**: `storeIds(): Promise<UserStoreIds>`
- **Params**: none
- **Result**: `{storeIds: StoreIdEntry[], storeIdentities: StoreIdentityInput[]}`: the user's synced store ids and the per-user path values.
- **Errors**: Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: What this device stored; with `?legacy-store=1|fail`, the fixture user's Steam ids.
- **Notes**: The window does not call it.

### `planStoreIdMigration`

- **Since**: `0.4.0`
- **Signature**: `planStoreIdMigration(namespace: string, oldId: string, newId: string): Promise<MigrationPlan>`
- **Params**: `namespace`: `steam`; `oldId`: this device's account id; `newId`: the user's.
- **Result**: `{namespace, old, new, games: [{gameId, directories: [{from, to}]}], embedded: [{gameId, certainty: 'known' | 'likely'}]}`. An empty `games` means nothing moves.
- **Errors**: Live: `lapis.needsCore`.
- **Events**: None.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: Empty unless `?legacy-store=1|fail`, then three of the library's real games, the first `known` and the second `likely` embedded.
- **Notes**: The window does not call it.

### `migrateStoreId`

- **Since**: `0.4.0`
- **Signature**: `migrateStoreId(namespace: string, oldId: string, newId: string): Promise<MigrationReport>`
- **Params**: As `planStoreIdMigration`.
- **Result**: `{namespace, old, new, complete, games: [{gameId, step, snapshotId?, renamed, error?}]}`; `step` is `pending`, `snapshot`, `rename`, `marked`, `done` or `failed`.
- **Errors**: `migration.gameRunning` (`data.gameIds`), `migration.failed` (`data.report`). Live: `lapis.needsCore`.
- **Events**: `storeIdMigrationProgress` per game and step.
- **Live**: none: `lapis.needsCore` until core 0.1.0-beta.12 (`core-gate.ts`).
- **Mock**: With `?legacy-store=1` the first call throws `migration.gameRunning` for one game; the next migrates (about 400 ms per step). With `?legacy-store=fail` one game fails at `rename` the first time (`migration.failed` carries the report, the others stay done); the repeat call resumes and succeeds.
- **Notes**: A repeat call resumes. The window does not call it.
