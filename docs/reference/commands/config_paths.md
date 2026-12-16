# config_paths commands

Where a game's config files are (types: `src/lib/config-path-types.ts`; pure checks shared by the mock and the editor: `src/lib/config-path-logic.ts`). A rule is `{ path, snapshot }`: a source pattern (`{InstallDir}`, `%VAR%`, `~`, `$VAR`, a drive or `/` first; `*` and `?` stand for part of one folder or file name) and whether snapshots capture the matched files. `snapshot` defaults to `false` when the field is left out. Core: `lapis-engine` at v0.1.0-beta.8 (`config_paths.rs`, `config_rules.rs`); `engine_features` reports `configPaths: true`.

### `set_config_paths`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rules`: `Vec<ConfigPathRule>`, `rules` (`{ path, snapshot }`)
- **Result**: `GameEntity` with `configPaths` set (artwork paths absolutized, as `set_game_save_paths` does)
- **Notes (width)**: Since core v0.1.0-beta.8 the check is anchor-aware: an anchor is judged by the folder it stands for (`%DOCUMENTS%/My Games/*.ini` is too wide, `%DOCUMENTS%/My Games/Foo/*.ini` is not), and `.local/state`, `.cache`, `public`, `public/documents` and `programdata` are shared folders too. The launcher's local check (`src/lib/wide-rule.ts`, with `save-rule-logic.ts`) mirrors core's `too_wide` at v0.1.0-beta.9 and is only an instant hint while typing: after Test, Save or Apply the answer is core's own `rules.tooWide` error (the live adapter returns it, the mock imitates it), never the local result, and the hint never blocks Test or Save. `scripts/tests/wide-rule-drift.test.ts` keeps it in step: it runs `cargo metadata`, reads core's canonical `protocol/v1/fixtures/rules/too-wide.json` from the resolved `lapis-engine` crate's repository (since v0.1.0-beta.9), and fails (naming the drift, or that the core layout changed) when the folder list or the anchor mappings differ from `wide-rule.ts`, or when `tooWideRule` judges any of the fixture's cases differently.
- **Errors**: `rules.invalidPattern` (blank, no anchor, a wildcard in the anchor, a `.`/`..`/`**` or empty segment, a trailing separator, longer than 1024 characters, a `{Store...}` variable, a wildcard in a folder segment of a `snapshot: true` rule, the same path twice, or more than 32 rules), `rules.tooWide` (the folder is a shared one, and a file name made only of `*` counts as the whole folder: `{InstallDir}/*`, `%APPDATA%/*.ini`), `game.running` (the game is running), `saves.restorePending` (a restore of the game's saves is unfinished), `game.notFound`; plus `EngineError` (`{code, message, notices?}`); `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: `gameChanged`
- **Example**: ``invoke('set_config_paths', { gameId, rules })``
- **Notes**: Replaces the whole list; an empty list removes the rules. The rules are checked first (count, then each rule's pattern, snapshot wildcards, width, duplicates) and only then the game's state. Files matched by a `snapshot: true` rule are captured with the saves under the category `config` and restored with them. The first launch after the covered set grows records a history entry noted `newly covered`: a baseline, not a change.

### `test_config_path`

- **Since**: `0.4.0`
- **Params**: `game_id`: `Uuid`, `gameId`; `rule`: `ConfigPathRule`, `rule`
- **Result**: `ConfigPathTest`: `{ matchedFiles: string[], totalBytes }`. `matchedFiles` is sorted; `totalBytes` is the summed size.
- **Errors**: the pattern errors of `set_config_paths` for the one rule (`rules.invalidPattern`, `rules.tooWide`), `game.notFound`; plus `EngineError`; `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke('test_config_path', { gameId, rule })``
- **Notes**: A dry run: resolves the pattern as the running game would (natively when it is not running) and lists what matches. Allowed while the game runs; records nothing. A variable this device does not have matches nothing, which is a result, not an error.
