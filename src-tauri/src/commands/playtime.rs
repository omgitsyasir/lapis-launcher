//! Play history: time played per day and game on this device.

use chrono::{DateTime, Utc};
use lapis_engine::{EngineError, PlaytimeDay};
use tauri::State;

use crate::engine::EngineState;

/// Days turn at midnight `utc_offset_minutes` from UTC; a bad offset is `playtime.invalidOffset`.
#[tauri::command]
pub async fn playtime_days(
    state: State<'_, EngineState>,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    utc_offset_minutes: i32,
    device_id: Option<String>,
) -> Result<Vec<PlaytimeDay>, EngineError> {
    state
        .engine()?
        .playtime_days(from, to, utc_offset_minutes, device_id.as_deref())
        .await
}
