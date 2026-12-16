# saves commands

Save snapshots and their history. TS types in `src/lib/types.ts`. All fail with the engine's open failure if the engine did not open; otherwise errors are the engine's `EngineError`.

### `snapshot_saves`

- **Since**: `0.3.0`
- **Params**: `request: LaunchRequestDto` (`request`): `{ gameId, action? }`
- **Result**: `SnapshotResult` `{ fingerprint, change: 'noSaves' | 'firstSeen' | 'unchanged' | 'changedOutside', skippedLinks, conflictCopy }`.
- **Errors**: engine errors (unknown game, unreadable save locations); exact codes come from the engine.
- **Events**: none
- **Example**: `snapshotSaves: (request) => invoke('snapshot_saves', { request })`
- **Notes**: Records the current saves into the lineage; reads and copies files.

### `restore_saves`

- **Since**: `0.3.0`
- **Params**: `request: LaunchRequestDto` (`request`), `save_id: String` (`saveId`)
- **Result**: `RestoreResult` `{ diverged: boolean, preserved: string | null }`.
- **Errors**: engine errors (unknown save id, game running, I/O failure).
- **Events**: none
- **Example**: `restoreSaves: (request, saveId) => invoke('restore_saves', { request, saveId })`
- **Notes**: Replaces the live saves with the snapshot; if they differ, `preserved` names the copy set aside first.

### `save_history`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `limit: u32` (`limit`)
- **Result**: `SaveLineageEntry[]` for that game.
- **Errors**: engine errors.
- **Events**: none
- **Example**: `saveHistory: (gameId, limit) => invoke('save_history', { gameId, limit })`
- **Notes**: Read-only. An entry noted `newly covered` is the first snapshot after the covered files grew (a new `snapshot: true` config path, see [config_paths](config_paths.md)); the window words it "New files covered (baseline, not a change)". Since core v0.1.0-beta.8 each `SaveLineageEntry` carries `categories` (`save`, `config`, `emulator`, ordered; `[]` for remote or older entries); the window shows them as pills per entry. For an entry with `[]` it falls back to what the game's `configPaths` and emulator binding cover now, marked "from current rules".

### `list_saves`

- **Since**: `0.3.0`
- **Params**: `limit_per_game: u32` (`limitPerGame`)
- **Result**: `SaveLineageEntry[]`, newest entries of every game, sorted by `recordedAt` descending.
- **Errors**: engine errors from `games()` or `save_history`; the first failure aborts the whole call.
- **Events**: none
- **Example**: `listSaves: (limitPerGame) => invoke('list_saves', { limitPerGame })`
- **Notes**: Calls `save_history` once per game in the library, sequentially; cost grows with library size.
