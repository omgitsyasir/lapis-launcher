# VersionApi

Installed version, update checks, pre-update snapshots and DLC. Source: `src/lib/version-types.ts`; live: `tauri-compat.ts`; mock: `mock-versions.ts` (fixtures in `src/lib/mock/version-fixtures.ts`).

### `setInstalledVersion`

- **Since**: `0.3.0`
- **Signature**: `setInstalledVersion(gameId: string, version: InstalledVersionInput | null): Promise<GameEntity>`
- **Params**: `gameId`; `version`: `null` forgets it.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: version.invalid. Mock: `version.invalid` for a bad `buildId`, `branch`, `depotId` or `manifestId`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_installed_version`](../commands/versions.md#set_installed_version) with `{ gameId, version }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Source is `manual`; the stored check's `updateAvailable` is recomputed.
- **Notes**: None.

### `checkLatestVersion`

- **Since**: `0.3.0`
- **Signature**: `checkLatestVersion(gameId: string): Promise<VersionCheck>`
- **Params**: `gameId`.
- **Result**: The check with `updateAvailable`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: version.unsupported, metadata.noProvider. Mock: the same.
- **Events**: Mock: `gameChanged`.
- **Live**: [`check_latest_version`](../commands/versions.md#check_latest_version) with `{ gameId }`
- **Mock**: No network; answers from `LATEST` fixtures; some games are unsupported.
- **Notes**: None.

### `snapshotBeforeUpdate`

- **Since**: `0.3.0`
- **Signature**: `snapshotBeforeUpdate(gameId: string, reason: string): Promise<PreUpdateSnapshot>`
- **Params**: `gameId`; `reason` matching `^[a-z][A-Za-z0-9]{0,31}$`.
- **Result**: `PreUpdateSnapshot` (`saveId`, `change`, `reason`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: saves.invalidReason. Mock: `saves.invalidReason`.
- **Events**: None.
- **Live**: [`snapshot_before_update`](../commands/versions.md#snapshot_before_update) with `{ gameId, reason }`
- **Mock**: Without an install folder: `noSaves`; otherwise a fixed save id with `firstSeen`. No history entry is recorded.
- **Notes**: None.

### `setDlcActive`

- **Since**: `0.3.0`
- **Signature**: `setDlcActive(gameId: string, dlcId: string, active: boolean | null): Promise<GameEntity>`
- **Params**: `gameId`; `dlcId`: canonical id; `active`: `null` follows `installed`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: library.invalidDlc. Mock: `library.invalidDlc`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_dlc_active`](../commands/versions.md#set_dlc_active) with `{ gameId, dlcId, active }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Updates the override and `active` in memory.
- **Notes**: None.

### `updateProvider`

- **Since**: `0.3.0`
- **Signature**: `updateProvider(gameId: string): Promise<boolean>`
- **Params**: `gameId`.
- **Result**: Whether any installed provider can update the game.
- **Errors**: Never rejects in live.
- **Events**: None.
- **Live**: No command, client-side: always `false` (v0.3.0 ships no updater).
- **Mock**: `true` only for games in `UPDATERS`.
- **Notes**: Only the preview says `true`.

### `updateGame`

- **Since**: `0.3.0`
- **Signature**: `updateGame(gameId: string): Promise<GameEntity>`
- **Params**: `gameId`.
- **Result**: The updated game.
- **Errors**: Live: always rejects `{code: 'version.noUpdater'}`. Mock: `version.noUpdater`, `version.upToDate`.
- **Events**: Mock: `gameChanged`.
- **Live**: No command, client-side: rejects `version.noUpdater`.
- **Mock**: Moves the version to the available one (source `provider`).
- **Notes**: Never invoked while `updateProvider` is false.
