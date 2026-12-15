# ProcessorApi

Executable processor tools and per-game choices. Source: `src/lib/processor-types.ts`; live: `tauri-compat.ts`; mock: `mock-processor.ts` (rules in `processor-logic.ts` and `processor-sim.ts`).

### `processorSettings`

- **Since**: `0.3.0`
- **Signature**: `processorSettings(): Promise<ProcessorSettings>`
- **Params**: none
- **Result**: The configured tools.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`processor_settings`](../commands/processor.md#processor_settings) with no args
- **Mock**: Empty in `empty` mode, else `SAMPLE_TOOLS`.
- **Notes**: None.

### `setProcessorSettings`

- **Since**: `0.3.0`
- **Signature**: `setProcessorSettings(settings: ProcessorSettings): Promise<void>`
- **Params**: `settings`.
- **Result**: Resolves when saved.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: processor.invalidTool. Mock: `processor.invalidTool` from `checkToolList`.
- **Events**: None.
- **Live**: [`set_processor_settings`](../commands/processor.md#set_processor_settings) with `{ settings }`
- **Mock**: Kept in memory.
- **Notes**: None.

### `setGameProcessor`

- **Since**: `0.3.0`
- **Signature**: `setGameProcessor(gameId: string, config: GameProcessorConfig): Promise<GameEntity>`
- **Params**: `gameId`; `config`: `enabled`, `toolId`, `exe`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running, processor.invalidConfig. Mock: `game.running`; `processor.invalidConfig` for an unknown tool or a bad exe.
- **Events**: Mock: `gameChanged`.
- **Live**: [`set_game_processor`](../commands/processor.md#set_game_processor) with `{ gameId, config }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: An unchanged tool and exe keep the last record; otherwise the status is `pending`.
- **Notes**: None.

### `rerunProcessor`

- **Since**: `0.3.0`
- **Signature**: `rerunProcessor(gameId: string): Promise<ProcessorRecord>`
- **Params**: `gameId`.
- **Result**: The new `ProcessorRecord`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: processor.notConfigured, game.notInstalled, game.running. Mock: the same.
- **Events**: Mock: `processorStarted`, then after 1.2 s `processorFinished` and `gameChanged`.
- **Live**: [`rerun_processor`](../commands/processor.md#rerun_processor) with `{ gameId }`
- **Mock**: Nothing runs; the outcome is a fixture or is simulated from the tool and exe name.
- **Notes**: None.

### `clearProcessorCache`

- **Since**: `0.3.0`
- **Signature**: `clearProcessorCache(gameId: string): Promise<GameEntity>`
- **Params**: `gameId`.
- **Result**: The updated game.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.running. Mock: `game.running`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`clear_processor_cache`](../commands/processor.md#clear_processor_cache) with `{ gameId }`; result passed through withUrls (artwork paths become asset URLs via `convertFileSrc`)
- **Mock**: Drops the record; status becomes `pending` or `off`.
- **Notes**: None.
