# uninstall commands

Uninstalling a game: the exact plan first, then the same options for real. `UninstallChoice`, `UninstallPlan` and `UninstallReport` are in `src/lib/play-types.ts`.

### `uninstall_plan`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `choice: UninstallChoice` (`choice`): `{ files, saves, snapshots, media, removeRecord, allowAdopted }` (all optional booleans defaulting to false; unknown fields are rejected).
- **Result**: `UninstallPlan`: the items that would be removed or kept (with reasons).
- **Errors**: engine errors (unknown game, game running); a `choice` with unknown fields fails argument deserialization.
- **Events**: none
- **Example**: `uninstallPlan: (gameId, choice) => invoke('uninstall_plan', { gameId, choice })`
- **Notes**: Dry run; deletes nothing. Config profiles follow `files`; caches and extra folders are never included.

### `uninstall_game`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `choice: UninstallChoice` (`choice`)
- **Result**: `UninstallReport`.
- **Errors**: engine errors (unknown game, game running, I/O failure).
- **Events**: `gameChanged` (record updated or removed) and `transferChanged` may follow from the engine
- **Example**: `uninstallGame: (gameId, choice) => invoke('uninstall_game', { gameId, choice })`
- **Notes**: Destructive and not undoable. Same options mapping as the plan, so the report matches the plan. `removeRecord` also deletes the library entry.
