# run_attributes commands

Attributes of a run: opaque string key/values (`src-tauri/src/commands/run_attributes.rs`). The launcher uses one, `private: "true"`, for Play privately. `launch_game` (`commands/library.rs`) passes `request.attributes` to the engine through `launch_attributes`, which keeps only `private` when its value is exactly `"true"`: any other key, and `private: "false"`, is dropped, so a run that is not private starts with no attributes.

### `run_attributes`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: the live run's attributes as a JSON object of strings
- **Errors**: `game.notRunning`
- **Events**: none
- **Example**: `runAttributes(gameId)` -> `invoke('run_attributes', { gameId })`
- **Notes**: Gone when the run ends.

### `set_run_attributes`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `changes`: JSON object, key to string; `null` removes the key
- **Result**: the whole map after the call
- **Errors**: `game.notRunning`; `run.invalidAttribute` (`data.paths`: one JSON pointer per offending key)
- **Events**: `runAttributesChanged { gameId, runId, attributes }`, once, only when something changed
- **Example**: `setRunAttributes(gameId, changes)` -> `invoke('set_run_attributes', ...)`
- **Notes**: All or nothing. A key matches `^[a-z][A-Za-z0-9.]{0,63}$`, a value is at most 256 bytes, a run holds at most 32. The UI does not call it yet: Play privately is chosen when the game starts.
