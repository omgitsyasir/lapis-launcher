# emulator commands

Binding a storefront emulator extension to a game. An emulator is an installed Overlay extension whose pack has the role `emulator` (since `0.4.0`; the `overlay:<namespace>-emulator` key convention is gone and a key's name means nothing). The role is the registry's: the `overlay[]` entry of the extension (`CapabilityDto.role`) while the registry lists it; a pack the registry omits (disabled, or with a problem) is judged by the `overlay.role` of its manifest. The namespace the pack stands in for is its `emulates` (`steam`, `epic`); app ids are read from canonical ids of that namespace only, so a pack without `emulates` gets no suggested app id and no DLC app ids. Nothing is written without `confirmed` (types: `src/lib/play-types.ts`).

**Target folders.** They come from the game's stored probe (`SteamworksInfo.libraries`: paths relative to the install folder, `/`-separated), not from a walk of the disk: the parent folder of every library whose file name is one of the pack's `replaces` targets (case-insensitive; fallback `steam_api64.dll`, `steam_api.dll`, `libsteam_api.so`), skipping paths below a `.lapis*` folder, sorted and without repeats. **Decision:** a game with no stored probe, or a probe that found Steamworks but lists no libraries (stored before the engine recorded them), is probed once (`probe_game_folder` by game id, which stores the probe and announces `gameChanged`) instead of refused, so bindings made before the upgrade can still be refreshed; it cannot loop, because a fresh probe has either no Steamworks info or a non-empty list. A probe that found no Steamworks library answers `emulator.noTarget` without probing again.

### `emulator_status`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorStatus` (`{ binding, candidates, suggestedAppId, info, targets, scanError }`; TS `EmulatorStatus` in `play-types.ts`). `binding` is `{ extensionId, appId, confirmed, files, notes }`; `notes: string[]` is new in `0.4.0`.
- **Errors**: `game.notFound` ("No such game."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('emulator_status', { gameId })``
- **Notes**: Read-only. `candidates` are the installed emulator packs (each with `emulates`); `usable` means enabled with no problem. `targets` lists the folders holding the library to replace (see above; it may probe the game once). A failure is returned in `scanError` (`emulator.notInstalled` when the game has no install dir, `emulator.noTarget`, `emulator.tooManyTargets` for more than 16 folders, or the probe's own error) with `targets: null`, not as a command error. `suggestedAppId` comes from the canonical id when it is in the namespace the chosen candidate `emulates`; `info` is `PlayInfo`. `binding.notes` (since `0.4.0`) holds one note when the game has achievements but the binding has no `steam_settings/achievements.json` (it did not fit the engine's 256 KiB per-file overlay limit, `MAX_EXTRA_BYTES` in lapis-engine `v0.1.0-beta.6`); an achievements lookup error leaves `notes` empty and does not fail the status. When binding, `achievements.json` is written pretty if it fits, else compact, else compact without descriptions (the generator returns a note), else dropped.

### `bind_emulator`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`; `app_id`: `String`, `appId`; `confirmed`: `bool`, `confirmed`
- **Result**: `EmulatorStatus` after binding
- **Errors**: `emulator.notConfirmed` (`confirmed` false), `game.notFound`, `emulator.notInstalled`, `emulator.protected` (game protection rules out an emulator), `extension.notFound`, `extension.notOverlay`, `extension.notUsable` (disabled or has a problem; message is the extension's `problem` when set), `internal` (engine data folder unknown), errors from finding the target folders (`emulator.noTarget`, `emulator.tooManyTargets`, a failed probe) and from generating the settings files; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible; `extensionsChanged` not triggered
- **Example**: ``invoke('bind_emulator', { gameId, extensionId, appId, confirmed })``
- **Notes**: Builds an `OverlayBinding` with generated settings files (identity from the engine's `steam` store identity, owned DLC of the `emulates` namespace, achievements) and stores it through `set_game_overlays`, replacing any other emulator's binding but keeping non-emulator overlays. Writes only the engine's overlay data; files are applied at launch. Extension id comparison is case-insensitive.

### `clear_emulator`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorStatus` after clearing
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``invoke('clear_emulator', { gameId })``
- **Notes**: Removes every emulator binding from the game's overlays, keeping other overlays. Succeeds as a no-op when nothing is bound.
