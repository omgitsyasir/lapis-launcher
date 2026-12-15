# engine commands

Engine connection status, defined in `src-tauri/src/commands/mod.rs`.

### `get_engine_status`

- **Since**: `0.3.0`
- **Params**: none
- **Result**: `EngineStatus` (`src/lib/types.ts`): `{ connected: boolean; error: EngineError | null; report: StartupReport | null }`. `connected` is true when the engine opened; `error` is the stored open failure; `report` is the startup report (interrupted/committed/failed transfers, launches, extension errors).
- **Errors**: never fails in practice (signature is `Result<_, EngineError>` but always returns `Ok`); an open failure is reported in `error`, not as a rejection.
- **Events**: none
- **Example**: `status: () => invoke('get_engine_status')`
- **Notes**: Read-only; no engine call is made. The window calls it to decide whether to show the open-failure screen.
