# scripts commands

Launch scripts: the global settings, a game's own hooks, and trying one out. TS types in `src/lib/script-types.ts`. Errors are the engine's `EngineError` (or the engine's open failure).

### `scripts_settings`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `ScriptsSettings`.
- **Errors**: engine errors only.
- **Events**: none
- **Example**: `scriptsSettings: () => invoke('scripts_settings')`
- **Notes**: Read-only.

### `set_scripts_settings`

- **Since**: `0.3.0`
- **Params**: `settings: ScriptsSettings` (`settings`)
- **Result**: `void`
- **Errors**: engine validation or persistence errors.
- **Events**: none
- **Example**: `setScriptsSettings: (settings) => invoke('set_scripts_settings', { settings })`
- **Notes**: Replaces the global script settings.

### `set_game_scripts`

- **Since**: `0.3.0`
- **Params**: `game_id: Uuid` (`gameId`), `scripts: GameScripts` (`scripts`)
- **Result**: `GameEntity` with media paths made absolute (the adapter also runs `withUrls`).
- **Errors**: engine errors (unknown game, invalid hook definitions).
- **Events**: engine `gameChanged` is expected from the engine; not emitted in this file.
- **Example**: `setGameScripts: async (gameId, scripts) => withUrls(await invoke<GameEntity>('set_game_scripts', { gameId, scripts }))`
- **Notes**: Replaces the game's hooks.

### `test_script`

- **Since**: `0.3.0`
- **Params**: `game_id: Option<Uuid>` (`gameId`), `hook: Hook` (`hook`: `preLaunch | postLaunch | postExit`), `script: ScriptHook` (`script`)
- **Result**: `ScriptReport`.
- **Errors**: engine errors (unknown game, script cannot be started). A script that runs and fails is reported in the `ScriptReport`.
- **Events**: none
- **Example**: `testScript: (gameId, hook, script) => invoke('test_script', { gameId, hook, script })`
- **Notes**: Actually executes the script, so it has side effects; `gameId` may be `null` to try it without a game.
