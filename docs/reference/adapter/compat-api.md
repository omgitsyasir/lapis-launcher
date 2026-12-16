# CompatApi

Compatibility probe and save-path suggestions. Source: `src/lib/compat-types.ts`; live: `tauri-compat.ts`; mock: `mock-compat.ts` (fixtures in `src/lib/mock/compat-fixtures.ts`).

### `engineFeatures`

- **Since**: `0.4.0`
- **Signature**: `engineFeatures(): Promise<EngineFeatures>`
- **Params**: none.
- **Result**: `{ achievementSources: boolean; configPaths: boolean }`: which optional engine capabilities the pinned core has.
- **Errors**: None in practice.
- **Events**: None.
- **Live**: [`engine_features`](../commands/engine.md#engine_features). Both are `true` on the pinned core v0.1.0-beta.8 (`achievementSources` since core `a10df95`, `configPaths` since core's `ConfigPathRule`).
- **Mock**: Both flags are always `true` (as live).
- **Notes**: The Add-game wizard gates on these flags, never on a version string.

### `probeGame`

- **Since**: `0.3.0`
- **Signature**: `probeGame(gameId: string): Promise<CompatProbe | null>`
- **Params**: `gameId`.
- **Result**: The probe stored on the game, or `null`. Runs no probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`game_probe`](../commands/compat.md#game_probe) with `{ gameId }`.
- **Mock**: Returns the game's `probe` field (seeded for sample games); `null` for an unknown game instead of rejecting.
- **Notes**: None.

### `suggestRules`

- **Since**: `0.4.0`
- **Signature**: `suggestRules(gameId: string): Promise<RuleSuggestions>`
- **Params**: `gameId`.
- **Result**: `{ savePaths, achievementSources, configPaths, warnings }` (`src/lib/suggestion-types.ts`); each list holds `{ rule, reason }`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notFound. Mock: `game.notFound`.
- **Events**: None.
- **Live**: [`suggest_rules`](../commands/compat.md#suggest_rules) with `{ gameId }`.
- **Mock**: Deterministic fixtures by game: every game gets a config suggestion `{InstallDir}/cfg/settings.ini` and an achievement source `{InstallDir}/steam_settings/saves/*/achievements.json` (format `gse`); steam-linked games also get a config suggestion with the reason "from the Steam store page" (what core's stored describe hints give) and a save rule `%APPDATA%/<title without spaces>/saves` ("Ludusavi manifest"). The game `tidewake`, or any game with `?features=suggestWarn`, gets the warning `wiki.unavailable`. As in core, a suggestion equal to a rule the game already holds is left out. Never changes the game.
- **Notes**: Edit Game's Suggestions… dialog and the wizard's Achievement sources and Config files steps use it; the wizard falls back to the probe's `suggested*` lists (CompatProbe, optional) only if the call fails. `CompatProbe` also gained the optional `suggestedSavePaths`, `suggestedAchievementSources`, `suggestedConfigPaths` and `suggestionWarnings`; the mock's fixtures carry the achievement and config lists. `SaveSuggestions` gained `manifest` and `SuggestedRule.provider` (`suggestSavePaths`).

### `rescanGame`

- **Since**: `0.3.0`
- **Signature**: `rescanGame(gameId: string): Promise<CompatProbe>`
- **Params**: `gameId`; installed-here games only.
- **Result**: A fresh probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Codes: game.notInstalled. Mock: `game.notFound`, `game.notInstalled`.
- **Events**: Mock: `gameChanged`.
- **Live**: [`probe_game_folder`](../commands/compat.md#probe_game_folder) with `{ target: { gameId } }`
- **Mock**: Replaces the probe with a fixture (or a generic one).
- **Notes**: None.

### `probeFolder`

- **Since**: `0.3.0`
- **Signature**: `probeFolder(path: string): Promise<CompatProbe>`
- **Params**: `path`: any folder.
- **Result**: A probe.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: a blank path gives `game.notInstalled`.
- **Events**: None.
- **Live**: [`probe_game_folder`](../commands/compat.md#probe_game_folder) with `{ target: { path } }`
- **Mock**: Always the fixed `FOLDER_PROBE`.
- **Notes**: None.

### `suggestSavePaths`

- **Since**: `0.3.0`
- **Signature**: `suggestSavePaths(gameId: string): Promise<SaveSuggestions>`
- **Params**: `gameId`.
- **Result**: Suggested save rules.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`). Mock: `game.notFound`.
- **Events**: None.
- **Live**: [`suggest_save_paths`](../commands/compat.md#suggest_save_paths) with `{ gameId }`
- **Mock**: Fixtures by game.
- **Notes**: None.

### `processorStatus`

- **Since**: `0.3.0`
- **Signature**: `processorStatus(gameId: string): Promise<ProcessorStatus | null>`
- **Params**: `gameId`.
- **Result**: The processor's status, or `null`.
- **Errors**: Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: None.
- **Live**: [`processor_status`](../commands/processor.md#processor_status) with `{ gameId }`.
- **Mock**: Returns the stored `processor.status`; `null` for an unknown game.
- **Notes**: Declared on `CompatApi` but implemented next to the other compat calls in `tauriCompat`.
