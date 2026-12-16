# emulator commands

Binding a storefront emulator extension to a game. An emulator is an installed Overlay extension whose pack has the role `emulator` (since `0.4.0`; the `overlay:<namespace>-emulator` key convention is gone and a key's name means nothing). The role is the registry's: the `overlay[]` entry of the extension (`CapabilityDto.role`) while the registry lists it; a pack the registry omits (disabled, or with a problem) is judged by the `overlay.role` of its manifest. The namespace the pack stands in for is its `emulates` (`steam`, `epic`); app ids are read from canonical ids of that namespace only, so a pack without `emulates` gets no suggested app id and no DLC app ids. Nothing is written without `confirmed` (types: `src/lib/play-types.ts`).

**Prepare packs (since `0.4.0`).** A pack whose manifest declares `overlay.prepare` (schema 2) stages its own settings before each launch, so the launcher writes none for it. `EmulatorCandidate.prepare` (`bool`, from the manifest; the registry entry carries no such field) says so. Its binding has no `extra_files`: `binding.files` is `[]`, `binding.notes` is `["The emulator writes its settings at launch."]`, and `binding.appId` is the id the binding was made with or, when that is absent, the game's canonical id key in the `emulates` namespace. The app id typed at bind time is still validated (`emulator.invalidAppId`). Because the app id the emulator gets through `prepare` is the game's canonical id key, binding also makes that id match the typed one (see `bind_emulator`). Legacy packs (no `prepare`) are unchanged: generated settings files, rebuilt at launch (see [`launch_game`](library.md#launch_game)).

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
- **Params**: `game_id`: `Uuid`, `gameId`; `extension_id`: `String`, `extensionId`; `app_id`: `String`, `appId`; `confirmed`: `bool`, `confirmed`; `relink`: `Option<bool>`, `relink` (default `false`; only a prepare pack uses it)
- **Result**: `EmulatorStatus` after binding
- **Errors**: `emulator.notConfirmed` (`confirmed` false), `emulator.appIdConflict` (prepare pack, the game is already `<emulates>:<other id>` and `relink` is false; the message names both ids), the `relink_game` errors passed through unchanged (`game.idInUse`, `game.running`, `game.busy`, `transfer.active`, `metadata.busy`), `game.notFound`, `emulator.notInstalled`, `emulator.protected` (game protection rules out an emulator), `extension.notFound`, `extension.notOverlay`, `extension.notUsable` (disabled or has a problem; message is the extension's `problem` when set), `internal` (engine data folder unknown), errors from finding the target folders (`emulator.noTarget`, `emulator.tooManyTargets`, a failed probe) and from generating the settings files; plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible (also when the game is relinked); `extensionsChanged` not triggered
- **Example**: ``invoke('bind_emulator', { gameId, extensionId, appId, confirmed, relink })``
- **Notes**: Builds an `OverlayBinding` with generated settings files (identity from the engine's `steam` store identity, owned DLC of the `emulates` namespace, achievements) and stores it through `set_game_overlays`, replacing any other emulator's binding but keeping non-emulator overlays. Writes only the engine's overlay data; files are applied at launch. Extension id comparison is case-insensitive. **Prepare packs:** the binding is stored with no files, and before it is stored the game's canonical id is made `<emulates>:<appId>` through `relink_game` when it is not in that namespace (a `local:` game) or, with `relink: true`, when it holds another id there. A game already on the typed id is left alone; on another id without `relink` the bind is refused with `emulator.appIdConflict` and nothing changes. All checks run before the relink, so a refused bind never changes the game. Legacy packs ignore `relink`. After a relink the window reads the game again and may run a metadata refresh.

### `clear_emulator`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `EmulatorStatus` after clearing
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``invoke('clear_emulator', { gameId })``
- **Notes**: Removes every emulator binding from the game's overlays, keeping other overlays. Succeeds as a no-op when nothing is bound.
