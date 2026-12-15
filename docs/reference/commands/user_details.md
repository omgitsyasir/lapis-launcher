# user_details commands

The player's own details of a game, and its media folder. `UserDetailsInput` is in `src/lib/user-types.ts`.

### `set_user_details`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `input: UserDetailsInput` (`input`)
- **Result**: `GameEntity` with media paths made absolute (the adapter also runs `withUrls`).
- **Errors**: engine errors (unknown game, invalid input); engine open failure.
- **Events**: `gameChanged` expected from the engine
- **Example**: `setUserDetails: async (gameId, input) => withUrls(await invoke<GameEntity>('set_user_details', { gameId, input }))`
- **Notes**: Replaces the player's overrides for the game.

### `set_title`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `title: String` (`title`)
- **Result**: `GameEntity` with media paths made absolute.
- **Errors**: engine errors (unknown game, invalid title).
- **Events**: `gameChanged` expected from the engine
- **Example**: `setTitle: async (gameId, title) => withUrls(await invoke<GameEntity>('set_title', { gameId, title }))`
- **Notes**: none

### `open_media_folder`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`)
- **Result**: `void`
- **Errors**: engine open failure; `internal` ("The engine's media folder is not known."); `path.openFailed` ("The folder could not be made." / "The folder could not be opened.").
- **Events**: none
- **Example**: `openMediaFolder: (gameId) => invoke('open_media_folder', { gameId })`
- **Notes**: Creates `<media root>/<gameId>` if missing, then opens it in the OS file manager. Synchronous file I/O.
