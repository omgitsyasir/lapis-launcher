# editing commands

Adding a local game and editing its launch actions and save rules (adapter: `tauri.ts`).

### `add_local_game`

- **Since**: `0.3.0`
- **Params**: `input`: `AddGameInput`, `input` (`{ title, installDir, canonicalId? }`)
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `library.invalidTitle` (blank title after trim, "Give the game a title."), `library.invalidCanonicalId` (unparseable store id, "A store id looks like steam:1740300."); plus `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible (engine announces the new game)
- **Example**: ``withUrls(await invoke<GameEntity>('add_local_game', { input }))``
- **Notes**: Title, `installDir` and `canonicalId` are trimmed; a blank `canonicalId` means none. The game is created with no actions, ROMs, save paths or metadata. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `set_game_actions`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `actions`: `Vec<LaunchAction>`, `actions`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``withUrls(await invoke<GameEntity>('set_game_actions', { gameId, actions }))``
- **Notes**: Replaces the whole action list. Validation is the engine's (codes: TODO). Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.

### `set_game_save_paths`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rules`: `Vec<SavePathRule>`, `rules`
- **Result**: `GameEntity` (`src/lib/types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` possible
- **Example**: ``withUrls(await invoke<GameEntity>('set_game_save_paths', { gameId, rules }))``
- **Errors (since core v0.1.0-beta.8)**: every incoming rule (stored ones re-sent too) passes `check_save_paths` (`library.invalidSavePath`), then the first rule that is too wide fails `rules.tooWide` (message `'<path>' takes in far more than one game's files`: a shared folder such as `%APPDATA%` or `%DOCUMENTS%/My Games`, judged by the folder the anchor stands for). Both checks run before `game.running` / restore-pending. Rules already stored are never re-checked on their own, only when sent again.
- **Notes**: Replaces the whole save-rule list. The launcher's local check (`src/lib/wide-rule.ts`, with `save-rule-logic.ts`) mirrors core's `too_wide` at v0.1.0-beta.9 and is only an instant hint while typing: after Test, Save or Apply the answer is core's own `rules.tooWide` error (the live adapter returns it, the mock imitates it), never the local result, and the hint never blocks Test or Save. `scripts/tests/wide-rule-drift.test.ts` keeps it in step: it runs `cargo metadata`, reads core's canonical `protocol/v1/fixtures/rules/too-wide.json` from the resolved `lapis-engine` crate's repository (since v0.1.0-beta.9), and fails (naming the drift, or that the core layout changed) when the folder list or the anchor mappings differ from `wide-rule.ts`, or when `tooWideRule` judges any of the fixture's cases differently. Artwork paths are made absolute against the engine media root (`absolutize`); the adapter then converts them to asset URLs with `withUrls`.
