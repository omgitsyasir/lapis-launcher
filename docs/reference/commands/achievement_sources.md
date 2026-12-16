# achievement_sources commands

Where a game's achievement files are, and how to read them (types: `src/lib/achievement-types.ts`; pure checks shared by the mock and the editor: `src/lib/achievement-source-logic.ts`). A rule is `{ path, format }`: a source pattern (`{InstallDir}`, `%VAR%`, `~`, `$VAR`, a drive or `/` first; `*` and `?` stand for part of one folder or file name) and a format id from `achievement_formats`. The watcher reads the rules afresh on every poll, so they may change while the game runs. Core: `lapis-engine` at revision `a10df95` (`achievement_sources.rs`, `docs/reference/achievement-formats.md`); `engine_features` reports `achievementSources: true`.

### `set_achievement_sources`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rules`: `Vec<AchievementSource>`, `rules` (`{ path, format }`)
- **Result**: `GameEntity` with `achievementSources` set (artwork paths absolutized, as `set_game_save_paths` does)
- **Errors**: `achievements.unknownFormat` (a rule names a format `achievement_formats` does not list), `rules.invalidPattern` (blank, no anchor, a wildcard in the anchor, a `.`/`..`/`**` or empty segment, a trailing separator, longer than 1024 characters, or more than 32 rules), `rules.tooWide` (the folder before the first wildcard is a shared one: `%APPDATA%/*/...`, `{InstallDir}/*/...`, `%USERPROFILE%/Documents/*/...`), `game.notFound`; plus `EngineError` (`{code, message, notices?}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged`
- **Example**: ``invoke('set_achievement_sources', { gameId, rules })``
- **Notes**: Replaces the whole list; an empty list removes the rules. Rules are checked in order (format, pattern, width) and nothing is stored when one fails. Allowed while the game runs.

### `achievement_formats`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `Vec<AchievementFormatDto>`: `{ id, displayName, defaultPaths }`, in the fixed order `gse`, `codex`, `rune`, `onlineFix`, `ali213`. `defaultPaths` are where the layout usually lives, as source patterns.
- **Errors**: none in practice (the engine call cannot fail); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('achievement_formats')``
- **Notes**: Static list built into the engine; the editor offers `defaultPaths` as buttons that fill a rule's path.

### `test_achievement_source`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rule`: `AchievementSource`, `rule`
- **Result**: `AchievementSourceTest`: `{ matchedFiles: string[], parsed, unlocked, error? }`. `parsed` counts the achievements the readable files name (locked ones included), `unlocked` the unlocked ones; `error` (`{ code: 'achievements.sourceUnreadable', message }`) is the first file that could not be read and is left out when there is none.
- **Errors**: the pattern errors of `set_achievement_sources` for the one rule (`achievements.unknownFormat`, `rules.invalidPattern`, `rules.tooWide`), `game.notFound`; plus `EngineError`; `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('test_achievement_source', { gameId, rule })``
- **Notes**: A dry run: resolves the pattern as the running game would (natively when it is not running), reads what matches, and records nothing. A variable this device does not have matches nothing, which is a result, not an error.
