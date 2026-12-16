# playtime commands

Play history, every synced device's by default (adapter: `src/lib/adapter/tauri.ts`, mapping in `src/lib/playtime-map.ts`).

### `playtime_days`

- **Since**: `0.4.0`
- **Params**: `from`, `to`: RFC 3339 UTC instants, the window `[from, to)`; `utc_offset_minutes`: `i32`, `utcOffsetMinutes`, the offset from UTC at which days turn; `device_id`: optional `String`, `deviceId`, counts only that device's sessions (core beta.9)
- **Result**: `PlaytimeDay[]` (`{ date: "YYYY-MM-DD", gameId, seconds }`), sparse: only days and games with play, ordered by date and game; every device's synced sessions unless `deviceId` is given
- **Errors**: `EngineError` (`{code, message}`); `playtime.invalidOffset` for an offset of a day or more; `EngineState::engine()` fails with the engine's startup error if the engine did not open
- **Events**: none
- **Example**: ``invoke<PlaytimeDayWire[]>('playtime_days', { from, to, utcOffsetMinutes, deviceId })`` (`playtimeDays`)
- **Notes**: Async. The Stats device picker passes `deviceId` through `playtimeDays(deviceId?)`. The adapter asks for the past 365 local days and sums games per date into `{date, minutes}`.
