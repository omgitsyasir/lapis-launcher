# versions commands

The installed version, update checks, pre-update snapshots and DLC switches. TS types in `src/lib/version-types.ts`. Errors are the engine's `EngineError` (or the engine's open failure).

### `set_installed_version`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `version: Option<InstalledVersionInput>` (`version`): `{ buildId, branch?, label?, depots }`, or `null` to clear
- **Result**: `GameEntity` with media paths made absolute.
- **Errors**: engine errors (unknown game, invalid version).
- **Events**: `gameChanged` expected from the engine
- **Example**: `setInstalledVersion: async (gameId, version) => shown(await invoke<GameEntity>('set_installed_version', { gameId, version }))`
- **Notes**: Records the player's declared version; does not change files.

### `check_latest_version`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`)
- **Result**: `VersionCheck` `{ latestBuildId, branch, depots, checkedAt, updateAvailable }`.
- **Errors**: engine/provider errors (no provider id for the game, network failure).
- **Events**: none
- **Example**: `checkLatestVersion: (gameId) => invoke('check_latest_version', { gameId })`
- **Notes**: Network call to the metadata provider; the engine stores the last answer.

### `snapshot_before_update`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `reason: String` (`reason`)
- **Result**: `PreUpdateSnapshot` `{ saveId, change, reason }`.
- **Errors**: engine errors (unknown game, save I/O failure).
- **Events**: none
- **Example**: `snapshotBeforeUpdate: (gameId, reason) => invoke('snapshot_before_update', { gameId, reason })`
- **Notes**: Pins the current saves in the lineage before an update changes the install.

### `set_dlc_active`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `dlc_id: String` (`dlcId`), `active: Option<bool>` (`active`; `null` returns to the default)
- **Result**: `GameEntity` with media paths made absolute.
- **Errors**: engine errors (unknown game or DLC).
- **Events**: `gameChanged` expected from the engine
- **Example**: `setDlcActive: async (gameId, dlcId, active) => shown(await invoke<GameEntity>('set_dlc_active', { gameId, dlcId, active }))`
- **Notes**: Switches a DLC on or off for the game.
