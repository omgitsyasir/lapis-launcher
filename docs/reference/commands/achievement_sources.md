# achievement_sources commands

Where a game's achievement files are, and how to read them (types: `src/lib/achievement-types.ts`; pure checks shared by the mock and the editor: `src/lib/achievement-source-logic.ts`). A rule is `{ path, format }`: a source pattern (`{InstallDir}`, `%VAR%`, `~`, `$VAR`, a drive or `/` first; `*` and `?` stand for part of one folder or file name) and a format id from `achievement_formats`. The watcher reads the rules afresh on every poll, so they may change while the game runs. Core: `lapis-engine` at revision `a10df95` (`achievement_sources.rs`, `docs/reference/achievement-formats.md`); `engine_features` reports `achievementSources: true`.

### `set_achievement_sources`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rules`: `Vec<AchievementSource>`, `rules` (`{ path, format }`)
- **Result**: `GameEntity` with `achievementSources` set (artwork paths absolutized, as `set_game_save_paths` does)
- **Notes (width)**: Since core v0.1.0-beta.8 the check is anchor-aware: an anchor is judged by the folder it stands for (`%DOCUMENTS%/My Games/*.ini` is too wide, `%DOCUMENTS%/My Games/Foo/*.ini` is not), and `.local/state`, `.cache`, `public`, `public/documents` and `programdata` are shared folders too. The launcher's local check (`src/lib/wide-rule.ts`, with `save-rule-logic.ts`) mirrors core's `too_wide` at v0.1.0-beta.9 and is only an instant hint while typing: after Test, Save or Apply the answer is core's own `rules.tooWide` error (the live adapter returns it, the mock imitates it), never the local result, and the hint never blocks Test or Save. `scripts/tests/wide-rule-drift.test.ts` keeps it in step: it runs `cargo metadata`, reads core's canonical `protocol/v1/fixtures/rules/too-wide.json` from the resolved `lapis-engine` crate's repository (since v0.1.0-beta.9), and fails (naming the drift, or that the core layout changed) when the folder list or the anchor mappings differ from `wide-rule.ts`, or when `tooWideRule` judges any of the fixture's cases differently.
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
