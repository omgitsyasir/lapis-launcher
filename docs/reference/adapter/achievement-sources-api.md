# AchievementSourcesApi

Achievement source rules, formats and the dry run. Source: `src/lib/achievement-types.ts`; live: `tauri-achievements.ts`; mock: `mock-achievements.ts` (formats in `src/lib/mock/achievement-formats.ts`, checks in `src/lib/achievement-source-logic.ts`).

### `setAchievementSources`

- **Since**: `0.4.0`
- **Signature**: `setAchievementSources(gameId: string, rules: AchievementSource[]): Promise<GameEntity>`
- **Params**: `gameId`; `rules`: `{ path, format }[]`.
- **Result**: The game with `achievementSources` set.
- **Errors**: `achievements.unknownFormat`, `rules.invalidPattern`, `rules.tooWide`, `game.notFound`. Live: rejects with an `EngineError` (`{code, message}`).
- **Events**: `gameChanged`.
- **Live**: [`set_achievement_sources`](../commands/achievement_sources.md#set_achievement_sources) with `{ gameId, rules }`; the result goes through `withUrls`.
- **Mock**: Makes the engine's checks in the engine's order (`sourceProblem`): unknown format; blank, no anchor, wildcard in the anchor, `.`, `..`, `**` or empty segment, trailing separator, over 1024 characters or over 32 rules are `rules.invalidPattern`; an anchor with only a shared folder before the first wildcard is `rules.tooWide` (anchor-aware since core v0.1.0-beta.8, e.g. `%PROGRAMDATA%/*/achievements.json`; `src/lib/wide-rule.ts`, kept in step with core by `scripts/tests/wide-rule-drift.test.ts`). Stores the rules on the game and emits `gameChanged`.
- **Notes**: Replaces the whole list. Allowed while the game runs, as in core v0.1.0-beta.8 (`set_achievement_sources` has no running check: the watcher reads the rules afresh on every poll); the mock makes no such check either, unlike `setConfigPaths`, which answers `game.running`.

### `achievementFormats`

- **Since**: `0.4.0`
- **Signature**: `achievementFormats(): Promise<AchievementFormat[]>`
- **Params**: none.
- **Result**: `{ id, displayName, defaultPaths }[]`: `gse`, `codex`, `rune`, `onlineFix`, `ali213`.
- **Errors**: Live: rejects with an `EngineError` only if the engine did not open.
- **Events**: None.
- **Live**: [`achievement_formats`](../commands/achievement_sources.md#achievement_formats).
- **Mock**: The five formats with the display names and default paths copied from core's parsers at `a10df95`.
- **Notes**: The editor loads it once per tab.

### `testAchievementSource`

- **Since**: `0.4.0`
- **Signature**: `testAchievementSource(gameId: string, rule: AchievementSource): Promise<AchievementSourceTest>`
- **Params**: `gameId`; `rule`: `{ path, format }`.
- **Result**: `{ matchedFiles, parsed, unlocked, error? }`.
- **Errors**: the pattern errors above for the one rule, `game.notFound`.
- **Events**: None.
- **Live**: [`test_achievement_source`](../commands/achievement_sources.md#test_achievement_source) with `{ gameId, rule }`.
- **Mock**: Deterministic. A pattern under `{InstallDir}` in a `gse` or `codex` format matches one file with `parsed: 12`, `unlocked: 3`; a path containing `broken` matches one file and returns `error: { code: 'achievements.sourceUnreadable', ... }`; anything else matches nothing.
- **Notes**: Records nothing.
