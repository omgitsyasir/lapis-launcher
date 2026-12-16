# engine commands

Engine connection status, defined in `src-tauri/src/commands/mod.rs`.

### `get_engine_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `EngineStatus` (`src/lib/types.ts`): `{ connected: boolean; error: EngineError | null; report: StartupReport | null; notices: string[] }`. `connected` is true when the engine opened; `error` is the stored open failure; `report` is the startup report (interrupted/committed/failed transfers, launches, extension errors, and `bundled`: `{ installed, updated, failed: [{ file, reason }] }` for the official extensions installed on open). `notices` (since `0.4.0`) are messages for the person that the launcher made while opening, today only that a Steam Web API key from an older launcher could not be carried over to `lapis-meta-steam`; the window adds each to the activity list as a warning once.
- **Errors**: never fails in practice (signature is `Result<_, EngineError>` but always returns `Ok`); an open failure is reported in `error`, not as a rejection.
- **Events**: none
- **Example**: `status: () => invoke('get_engine_status')`
- **Notes**: Read-only; no engine call is made (the legacy key migration that fills `notices` ran when the engine opened: see below). The window calls it to decide whether to show the open-failure screen.

### `engine_features`

- **Since**: `0.4.0`
- **Params**: none
- **Result**: `EngineFeatures` (`src/lib/compat-types.ts`): `{ achievementSources: boolean; configPaths: boolean }`. Both are `true` on the pinned core v0.1.0-beta.8.
- **Errors**: none (the command cannot fail).
- **Events**: none
- **Example**: `engineFeatures: () => invoke('engine_features')`
- **Notes**: Static; no engine call is made. Decision (kept on purpose): the flags gate UI for a pinned core that lacks a feature; retiring them would touch the wizard, EditGameDialog and the mock's switches for no behaviour change, and the command stays a cheap gate for the next core feature, so no new flag was added for beta.8. `achievementSources` became `true` with core `AchievementSource` rules (see [achievement_sources](achievement_sources.md)); `configPaths` became `true` with core `ConfigPathRule`, `set_config_paths` and the dry run (see [config_paths](config_paths.md)). The Add-game wizard shows its Achievement sources and Config files steps only for flags that are `true`.

### Engine configuration

Not a command: `engine_config` (`src-tauri/src/engine.rs`) builds the `EngineConfig` the engine opens with: the data folder and the bundled extensions folder, and `EngineConfig.save_manifest.id_namespaces = ["steam"]`. Core never interprets a canonical-id namespace; listing `steam` lets it match `steam:<id>` games against the Ludusavi manifest's Steam ids (otherwise only by title). Only `lapis-meta-steam` is a bundled metadata provider, so no other namespace is listed. The manifest URL and its 7-day refresh stay at core's defaults.

### Legacy Steam Web API key

Not a command: what happens once when the engine opens. Older launchers wrote `{"webApiKey": "<32 hex>"}` to `<data dir>/extension-data/lapis-meta-steam/config.json`. Since core v0.1.0-beta.7 the engine keeps extension config in `<data dir>/.lapis/extension-config.json` and secrets in the OS keychain, and never writes that folder's `config.json`, so a valid key found there (read before the engine opens, read-only or not) is always an older launcher's. After opening, the key is stored with `set_extension_config`: as a plain setting when the schema's `webApiKey` is plain, into the keychain when it is `format: "secret"`. Once the engine holds a key (stored now or already), `webApiKey` is removed from that file and its other members are kept (a file left empty is deleted): lapis-meta-steam 0.5.0-beta.2+ falls back to that file's key when no secret is set, so a key left there would come back after the player clears the setting. Outcomes (the notices go to `EngineStatus.notices`): the engine already holds a key (`secretsSet` has `/webApiKey`, or the config has one): nothing is written to the engine, the legacy `webApiKey` is still removed from the file and there is no notice; the keychain is unavailable or the engine refuses: the file is kept, a notice says the key could not be saved to the system keychain and will be tried again at the next start; the extension has no `webApiKey` setting (or is not installed): the file is kept, so a later lapis-meta-steam that declares the secret carries it over, and a notice asks the person to enter it again, shown once (a `config.json.notice-shown` marker next to the file records that; it is removed once the engine holds a key). The key is never logged, serialised or returned.
