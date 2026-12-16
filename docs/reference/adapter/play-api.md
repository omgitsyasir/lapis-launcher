# PlayApi

Identity, emulator binding, suspend and resume, uninstall. Source: `src/lib/play-types.ts`; live: `tauri.ts`; mock: `mock-play.ts` (which also hooks `launchGame` and `stopGame` in `mock.ts`).

### `getIdentity`

- **Since**: `0.3.0`
- **Signature**: `getIdentity(): Promise<Identity>`
- **Params**: none
- **Result**: `Identity` (`accountName`, `steamId64`, `language`, `generated`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`get_identity`](../commands/identity.md#get_identity) with no args
- **Mock**: In memory: `Player`, a random Steam ID, `english`, `generated: true`. Live, the engine keeps the name and id (`store_identity`) and the language (`host.language`, as a BCP 47 tag; the adapter still speaks Steam names); see [identity](../commands/identity.md).
- **Notes**: None.

### `setIdentity`

- **Since**: `0.3.0`
- **Signature**: `setIdentity(identity: Identity): Promise<Identity>`
- **Params**: `identity`.
- **Result**: The stored identity.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: identity.invalid. Mock: `identity.invalid` for a name that is empty, over 32 characters, has `=` or a newline, or starts with `[`, `#` or `;`; for a Steam ID64 outside personal accounts; or an unknown language.
- **Events**: None.
- **Live**: [`set_identity`](../commands/identity.md#set_identity) with `{ identity }`
- **Mock**: Sets `generated: false`.
- **Notes**: None.

### `regenerateSteamId`

- **Since**: `0.3.0`
- **Signature**: `regenerateSteamId(): Promise<Identity>`
- **Params**: none
- **Result**: The identity with a new fake Steam ID.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`regenerate_steam_id`](../commands/identity.md#regenerate_steam_id) with no args
- **Mock**: A random ID; `generated` becomes false.
- **Notes**: An explicit player action.

### `emulatorStatus`

- **Since**: `0.3.0`
- **Signature**: `emulatorStatus(gameId: string): Promise<EmulatorStatus>`
- **Params**: `gameId`.
- **Result**: Binding (`{ extensionId, appId, confirmed, files, notes }`; `files` always `[]`, `notes` is the prepare note), candidate emulators, suggested app id, play info, scan targets and scan error.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `game.notFound`.
- **Events**: None.
- **Live**: [`emulator_status`](../commands/emulator.md#emulator_status) with `{ gameId }`
- **Mock**: Candidates are Overlay extensions whose pack has the role `emulator` (the registry entry while it lists the pack, else the manifest stand-in in `mock/extension-configs.ts`, so the disabled `lapis-emu-epic` is still listed); each carries `emulates`, which decides the suggested app id; fixture roles (`denuvo`, `noDll`, `multiplayer`) decide blocking and scan errors. `binding.notes` is the prepare note and `files` is `[]`, also for the seeded protected fixture. Each candidate has `prepare`, taken like live from the registry entry's `prepare` (the mock's overlay entries carry `prepare` and `prepareOptional: false`), the manifest stand-in only for a pack the registry omits; `prepare` is `true` for every mock emulator except `lapis-emu-epic` (stand-in `prepare: false`). A pack without `prepare` is `usable: false` with `problem` "This emulator package is too old: update it to a version that prepares its own settings." as live. `prepareOptional` is not surfaced.
- **Notes**: None.

### `bindEmulator`

- **Since**: `0.3.0`
- **Signature**: `bindEmulator(gameId: string, extensionId: string, appId: string, confirmed: boolean, relink?: boolean): Promise<EmulatorStatus>`
- **Params**: `gameId`; `extensionId`; `appId`: 1 to 10 digit Steam app id; `confirmed`; `relink` (default `false`): lets a bind change the game's id to the typed one.
- **Result**: The new status.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: emulator.notConfirmed, game.invalidId (a typed app id that is not 1 to 10 digits, checked before any relink), emulator.appIdConflict, emulator.packageTooOld (the pack does not declare `overlay.prepare`). Mock: `emulator.notConfirmed`, `game.invalidId`, `emulator.notInstalled`, `emulator.protected`, `extension.notFound`, `extension.notOverlay`, `extension.notUsable`, `emulator.packageTooOld`, `emulator.noTarget`, `emulator.appIdConflict`.
- **Events**: None.
- **Live**: [`bind_emulator`](../commands/emulator.md#bind_emulator) with `{ gameId, extensionId, appId, confirmed, relink }`
- **Mock**: Keeps the binding in memory, with no files and the prepare note; the checks run in live order (confirmed, app id, game, protection, pack, target, conflict) and a relink emits `gameChanged`.
- **Notes**: Refused unless `confirmed` is true. On `emulator.appIdConflict` the game page offers two choices: `Use <typed>` (changes the game's id) rebinds with `relink: true`, `Use <existing>` rebinds with the game's own id and `relink: false`. After a successful bind the library store reads the game again.

### `clearEmulator`

- **Since**: `0.3.0`
- **Signature**: `clearEmulator(gameId: string): Promise<EmulatorStatus>`
- **Params**: `gameId`.
- **Result**: The new status.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`clear_emulator`](../commands/emulator.md#clear_emulator) with `{ gameId }`
- **Mock**: Deletes the in-memory binding.
- **Notes**: None.

### `playInfo`

- **Since**: `0.3.0`
- **Signature**: `playInfo(gameId: string): Promise<PlayInfo>`
- **Params**: `gameId`.
- **Result**: Overlay and suspend restrictions, uninstall and overlay capabilities, install origin.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`play_info`](../commands/play.md#play_info) with `{ gameId }`
- **Mock**: The `denuvo` fixture blocks overlays; the `multiplayer` fixture refuses suspend.
- **Notes**: None.

### `suspendGame`

- **Since**: `0.3.0`
- **Signature**: `suspendGame(gameId: string): Promise<void>`
- **Params**: `gameId`.
- **Result**: Resolves when suspended.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.suspendUnsupported, game.notRunning. Mock: `game.notRunning`; `game.suspendUnsupported` for the `multiplayer` fixture.
- **Events**: Mock: `gameStateChanged` (Suspended), `gameSuspended`.
- **Live**: [`suspend_game`](../commands/play.md#suspend_game) with `{ gameId }`
- **Mock**: A no-op if already Suspended.
- **Notes**: None.

### `resumeGame`

- **Since**: `0.3.0`
- **Signature**: `resumeGame(gameId: string): Promise<void>`
- **Params**: `gameId`.
- **Result**: Resolves when resumed.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notRunning. Mock: `game.notRunning` unless Running or Suspended.
- **Events**: Mock: `gameStateChanged` (Running), `gameResumed`.
- **Live**: [`resume_game`](../commands/play.md#resume_game) with `{ gameId }`
- **Mock**: A no-op if already Running.
- **Notes**: None.

### `uninstallPlan`

- **Since**: `0.3.0`
- **Signature**: `uninstallPlan(gameId: string, choice: UninstallChoice): Promise<UninstallPlan>`
- **Params**: `gameId`; `choice`: `files`, `saves`, `snapshots`, `media`, `removeRecord`, `allowAdopted`.
- **Result**: What would be removed and kept, and the state afterwards. Removes nothing.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running, uninstall.adoptedInstall. Mock: the same two codes.
- **Events**: None.
- **Live**: [`uninstall_plan`](../commands/uninstall.md#uninstall_plan) with `{ gameId, choice }`
- **Mock**: Fixed sizes per category (for example saves 14 MB, media 31 MB).
- **Notes**: None.

### `uninstallGame`

- **Since**: `0.3.0`
- **Signature**: `uninstallGame(gameId: string, choice: UninstallChoice): Promise<UninstallReport>`
- **Params**: `gameId`; `choice`.
- **Result**: `UninstallReport` (removed, kept, `safetySaveId`, `recordRemoved`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running, uninstall.adoptedInstall. Mock: the same.
- **Events**: Mock: `gameStateChanged` with `state: null` when the record is removed, or `Available` when only files go.
- **Live**: [`uninstall_game`](../commands/uninstall.md#uninstall_game) with `{ gameId, choice }`
- **Mock**: Nothing touches disk; takes a safety snapshot when `saves` is set; `snapshots` purges the game's history; `removeRecord` deletes the game from memory.
- **Notes**: None.
