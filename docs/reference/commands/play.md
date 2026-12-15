# play commands

Suspending and resuming a running game, and what the window may offer for it. There is no global hotkey; these are buttons on the game page (types: `src/lib/play-types.ts`).

### `suspend_game`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `void`
- **Errors**: `game.suspendUnsupported` (e.g. protection refusal, see `PlayInfo.suspendRefusal`); others: TODO; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameSuspended`
- **Example**: ``invoke('suspend_game', { gameId })``
- **Notes**: Suspends the game's processes via the engine.

### `resume_game`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `void`
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameResumed`
- **Example**: ``invoke('resume_game', { gameId })``
- **Notes**: Resumes a suspended game.

### `play_info`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `PlayInfo` (`{ overlayBlocked, overlayAskFirst, protectionNotice, suspendRefusal, canUninstall, canConfigureOverlay, installOrigin }`)
- **Errors**: `game.notFound` ("No such game."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('play_info', { gameId })``
- **Notes**: Computed from the game's recorded protection and capabilities only; the engine's install-folder scan at launch can still refuse later.
