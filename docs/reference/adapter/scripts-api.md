# ScriptsApi

Pre-launch, post-launch and post-exit hooks. Source: `src/lib/script-types.ts`; live: `tauri.ts`; mock: `mock-scripts.ts` (checks from `src/lib/script-check.ts`).

### `scriptsSettings`

- **Since**: `0.3.0`
- **Signature**: `scriptsSettings(): Promise<ScriptsSettings>`
- **Params**: none
- **Result**: `ScriptsSettings` (`enabled`, `global` hooks).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`scripts_settings`](../commands/scripts.md#scripts_settings) with no args
- **Mock**: Starts disabled with no global hooks.
- **Notes**: None.

### `setScriptsSettings`

- **Since**: `0.3.0`
- **Signature**: `setScriptsSettings(settings: ScriptsSettings): Promise<void>`
- **Params**: `settings`.
- **Result**: Resolves when saved.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: script.invalid. Mock: `script.invalid` for a bad hook or a `sh` script (the mock is a Windows host).
- **Events**: None.
- **Live**: [`set_scripts_settings`](../commands/scripts.md#set_scripts_settings) with `{ settings }`
- **Mock**: Kept in memory.
- **Notes**: None.

### `setGameScripts`

- **Since**: `0.3.0`
- **Signature**: `setGameScripts(gameId: string, scripts: GameScripts): Promise<GameEntity>`
- **Params**: `gameId`; `scripts`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: script.invalid. Mock: the same.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_game_scripts`](../commands/scripts.md#set_game_scripts) with `{ gameId, scripts }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Stores the hooks on the game.
- **Notes**: None.

### `testScript`

- **Since**: `0.3.0`
- **Signature**: `testScript(gameId: string | null, hook: Hook, script: ScriptHook): Promise<ScriptReport>`
- **Params**: `gameId` (`null` for a global test); `hook`; `script`.
- **Result**: `ScriptReport` (exit code, output tails, duration, `timedOut`).
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: script.invalid, game.notInstalled. Mock: `script.invalid` (empty or invalid), `game.notInstalled` when the game has no folder.
- **Events**: None.
- **Live**: [`test_script`](../commands/scripts.md#test_script) with `{ gameId, hook, script }`
- **Mock**: Nothing runs. Text containing `sleep` times out; `exit N` exits with N; otherwise exit 0 with the last line as stdout. Duration is a fixed 42 ms.
- **Notes**: None.
