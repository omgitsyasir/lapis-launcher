# compat commands

Game folder probing and save-path suggestions (adapter: `src/lib/adapter/tauri-compat.ts`).

### `probe_game_folder`

- **Since**: `0.3.0`
- **Params**: `target`: `ProbeTarget` (engine enum), `target`: `{ gameId }` or `{ path }`
- **Result**: `GameProbe`, TS `CompatProbe` (`src/lib/compat-types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged` is possible when probing by game id (the engine stores and announces the probe); otherwise none
- **Example**: ``invoke<CompatProbe>('probe_game_folder', { target: { gameId } })` (`rescanGame`); `{ target: { path } }` (`probeFolder`)`
- **Notes**: Async; delegates straight to `LapisEngine::probe_game_folder`. Since core v0.1.0-beta.8 the probe also carries `suggestedSavePaths`, `suggestedAchievementSources`, `suggestedConfigPaths` (each `{rule, reason}`) and `suggestionWarnings` (codes of sources that could not answer); they are optional in TS (older stored probes). The probe runs before a new game has any metadata, so it cannot hold the store page's config hints: the wizard asks `suggest_rules` for its achievement and config steps and uses the probe's lists only if that fails; it does not show `suggestedSavePaths` (its save step uses `suggest_save_paths`, which merges the same sources). With a game id the engine stores the result on the game, with a path it is a one-off scan. `probeGame` in the adapter does not call this; it uses `game_probe`. Error codes are defined by lapis-engine (not in this repo): TODO.

### `suggest_save_paths`

- **Since**: `0.3.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `SaveSuggestions` (`src/lib/compat-types.ts`)
- **Errors**: `EngineError` (`{code, message, notices?}`, structured, not a plain String); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('suggest_save_paths', { gameId })``
- **Notes**: Async, read-only suggestion list from the engine; nothing is saved until `set_game_save_paths`. Since core v0.1.0-beta.8 it merges PCGamingWiki and the Ludusavi manifest: `SaveSuggestions.manifest` (`{title, matchedBy}` or `null`), each `SuggestedRule.provider` (`pcgamingwiki` or `ludusavi`) and `matchedBy` gains `storeId` (a canonical `steam:` id matched against the manifest; the launcher opts in with `EngineConfig.save_manifest.id_namespaces = ["steam"]`, see [engine](engine.md)). Engine error codes: TODO.

### `suggest_rules`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `RuleSuggestions` (`src/lib/suggestion-types.ts`): `{ savePaths, achievementSources, configPaths, warnings }`; each list holds `{ rule, reason }`, best first, in the shape of its setter; `warnings` are error codes of sources that could not answer (e.g. `wiki.unavailable`)
- **Errors**: `game.notFound` for an unknown game (before any network); `EngineError` (`{code, message, notices?}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<RuleSuggestions>('suggest_rules', { gameId })`` (`suggestRules`)
- **Notes**: Async, read-only; nothing is stored (adding a rule goes through the setters). Sources, in order: describe hints stored on the game (e.g. the Steam extension's config path hints, written when metadata refreshes), folder markers, config files near the executable, the Ludusavi manifest, PCGamingWiki. Network: PCGamingWiki and the Ludusavi manifest URL only; an unreachable source only adds a warning. Used by Edit Game's Suggestions… dialog and the wizard's Achievement sources and Config files steps.

### `game_probe`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`
- **Result**: `GameProbe | null`, TS `CompatProbe | null`; `null` for an unknown game or one never probed
- **Errors**: `EngineError` (`{code, message, notices?}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<CompatProbe | null>('game_probe', { gameId })`` (`probeGame`)
- **Notes**: Async, read-only; returns the probe stored on the game without running one.
