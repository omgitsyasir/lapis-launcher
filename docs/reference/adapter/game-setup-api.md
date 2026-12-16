# GameSetupApi

Relink, install folder and emulator saves. Source: `src/lib/install-types.ts`; live: `tauri.ts`; mock: `mock-setup.ts`.

### `relinkGame`

- **Since**: `0.3.0`
- **Signature**: `relinkGame(gameId: string, canonicalId: string): Promise<GameEntity>`
- **Params**: `gameId`; `canonicalId`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.invalidId, game.idInUse, game.running, metadata.busy, transfer.active. Mock: `game.invalidId`, `game.running`, `game.idInUse`.
- **Events**: Mock: `gameChanged` (none when the id is unchanged).
- **Live**: [`relink_game`](../commands/game_record.md#relink_game) with `{ gameId, canonicalId }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: No metadata or transfer checks.
- **Notes**: None.

### `setInstallDir`

- **Since**: `0.3.0`
- **Signature**: `setInstallDir(gameId: string, path: string | null): Promise<GameEntity>`
- **Params**: `gameId`; `path`: `null` forgets the folder.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.invalidInstallDir, game.installDirTaken. Mock: those plus `game.running`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_install_dir`](../commands/game_record.md#set_install_dir) with `{ gameId, path }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: `null` sets state `Catalog`; a path sets `Installed` when the game has actions, else `Staged`.
- **Notes**: None.

### `recalculateInstallSize`

- **Since**: `0.3.0`
- **Signature**: `recalculateInstallSize(gameId: string): Promise<number>`
- **Params**: `gameId`.
- **Result**: Size in bytes.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notInstalled. Mock: `game.notInstalled` without an install folder.
- **Events**: Mock: `gameChanged`.
- **Live**: [`recalculate_install_size`](../commands/game_record.md#recalculate_install_size) with `{ gameId }`
- **Mock**: Returns the stored size or a fixed 1,234,567,890 bytes; nothing is measured.
- **Notes**: None.

### `emulatorSaveDir`

- **Since**: `0.3.0`
- **Signature**: `emulatorSaveDir(gameId: string): Promise<EmulatorSaveDir>`
- **Params**: `gameId`.
- **Result**: `{path, exists, mode}`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`emulator_save_dir`](../commands/emulator_saves.md#emulator_save_dir) with `{ gameId }`
- **Mock**: A fixed `C:\LapisData\emulator-saves\<gameId>`; `exists` when an overlay layer is applied.
- **Notes**: None.

### `openEmulatorSaveDir`

- **Since**: `0.3.0`
- **Signature**: `openEmulatorSaveDir(gameId: string): Promise<void>`
- **Params**: `gameId`.
- **Result**: Resolves when opened.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`open_emulator_save_dir`](../commands/emulator_saves.md#open_emulator_save_dir) with `{ gameId }`
- **Mock**: Only checks that the game exists (`game.notFound`).
- **Notes**: None.

### `emulatorSavesMode`

- **Since**: `0.3.0`
- **Signature**: `emulatorSavesMode(): Promise<EmulatorSaves>`
- **Params**: none
- **Result**: `perGame` or `shared`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`emulator_saves_mode`](../commands/emulator_saves.md#emulator_saves_mode) with no args
- **Mock**: Starts `perGame`.
- **Notes**: None.

### `setEmulatorSavesMode`

- **Since**: `0.3.0`
- **Signature**: `setEmulatorSavesMode(mode: EmulatorSaves): Promise<void>`
- **Params**: `mode`.
- **Result**: Resolves when set.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `settings.invalid` for an unknown mode.
- **Events**: None.
- **Live**: [`set_emulator_saves_mode`](../commands/emulator_saves.md#set_emulator_saves_mode) with `{ mode }`
- **Mock**: Kept in memory.
- **Notes**: None.

### `pickExecutable`

- **Since**: `0.3.0`
- **Signature**: `pickExecutable(installDir: string | null): Promise<string | null>`
- **Params**: `installDir`: the dialog's start folder.
- **Result**: The file picked, or `null` if cancelled.
- **Errors**: Never rejects.
- **Events**: None.
- **Live**: No command, client-side: `open()` with `defaultPath: installDir`, a Programs filter (exe, bat, cmd, sh, x86_64, AppImage) and an All files filter.
- **Mock**: `<installDir>\Game.exe`, or `C:\Tools\processor.exe` without a folder.
- **Notes**: None.

## Add-game wizard

One stepped dialog serves both Add game (mode `add`) and Set up / folder changed for a game already in the library (mode `existing`). Pure rules: `src/lib/wizard-steps.ts`; state and api calls: `src/lib/stores/wizard.svelte.ts`.

- **Order**: Folder, Detect, Play action, Match, Add, Save locations, [Achievement sources], [Config files], Review. Existing mode drops Match and Add, and Folder when the game already has an install folder.
- **Commit point**: the Add step creates the record. Back cannot cross it; Cancel after it keeps the game.
- **Capability gating**: Achievement sources and Config files appear only when [`engineFeatures`](compat-api.md#enginefeatures) reports `achievementSources` / `configPaths`. Achievement sources (on in the mock by default) is the editor from [achievement-sources-api](achievement-sources-api.md) on the draft `wiz.achievementSources`; Config files is the `ConfigPathsTab` editor from [config-paths-api](config-paths-api.md) on the draft `wiz.configPaths`; the plan summary line is `Config paths: N`.
- **Calls per step**: Folder `pickFolder` (existing: `setInstallDir`); Detect `probeFolder` (existing: `rescanGame`, then `probeFolder`) and `processorSettings`; Match `searchGames`; Add `addLocalGame` then `suggestSavePaths` (existing: `suggestSavePaths` during Detect); Review `setGameActions`, `setGameSavePaths`, `setAchievementSources`, `setConfigPaths`, `setGameProcessor` for what changed.
