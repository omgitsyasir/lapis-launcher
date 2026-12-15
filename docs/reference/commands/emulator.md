# emulator commands

Binding a storefront emulator extension to a game. An emulator is an installed Overlay extension providing `overlay:<namespace>-emulator` for any namespace (`overlay:steam-emulator`, `overlay:epic-emulator`); other overlays such as `overlay:hd-textures` are not emulators (changed in `0.4.0`: no namespace is hardcoded). Nothing is written without `confirmed` (types: `src/lib/play-types.ts`).

### `emulator_status`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorStatus` (`{ binding, candidates, suggestedAppId, info, targets, scanError }`; TS `EmulatorStatus` in `play-types.ts`). `binding` is `{ extensionId, appId, confirmed, files, notes }`; `notes: string[]` is new in `0.4.0`.
- **Errors**: `game.notFound` ("No such game."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('emulator_status', { gameId })``
- **Notes**: Read-only. `candidates` are installed Overlay extensions providing an `overlay:<namespace>-emulator` key; `usable` means enabled with no problem. `targets` lists folders holding the library to replace (scan of the install dir for the emulator's `replaces`, falling back to `steam_api64.dll`, `steam_api.dll`, `libsteam_api.so`). A failed scan is returned in `scanError` (e.g. `emulator.notInstalled` when the game has no install dir) with `targets: null`, not as a command error. `suggestedAppId` comes from the canonical id; `info` is `PlayInfo`. `binding.notes` (since `0.4.0`) holds one note when the game has achievements but the binding has no `steam_settings/achievements.json` (it did not fit the engine's 256 KiB per-file overlay limit, `MAX_EXTRA_BYTES` in lapis-engine `v0.1.0-beta.6`); an achievements lookup error leaves `notes` empty and does not fail the status. When binding, `achievements.json` is written pretty if it fits, else compact, else compact without descriptions (the generator returns a note), else dropped.

### `bind_emulator`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`; `app_id`: `String`, `appId`; `confirmed`: `bool`, `confirmed`
- **Result**: `EmulatorStatus` after binding
- **Errors**: `emulator.notConfirmed` (`confirmed` false), `game.notFound`, `emulator.notInstalled`, `emulator.protected` (game protection rules out an emulator), `extension.notFound`, `extension.notOverlay`, `extension.notUsable` (disabled or has a problem; message is the extension's `problem` when set), `internal` (engine data folder unknown), errors from the target-folder scan and from generating the settings files; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible; `extensionsChanged` not triggered
- **Example**: ``invoke('bind_emulator', { gameId, extensionId, appId, confirmed })``
- **Notes**: Builds an `OverlayBinding` with generated settings files (identity, owned DLC, achievements) and stores it through `set_game_overlays`, replacing any other emulator's binding but keeping non-emulator overlays. Writes only the engine's overlay data; files are applied at launch. Extension id comparison is case-insensitive.

### `clear_emulator`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorStatus` after clearing
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``invoke('clear_emulator', { gameId })``
- **Notes**: Removes every emulator binding from the game's overlays, keeping other overlays. Succeeds as a no-op when nothing is bound.
