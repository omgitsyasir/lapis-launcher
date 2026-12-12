//! Stubbed commands. The engine is not wired yet, so lists are empty and
//! `get_engine_status` reports disconnected. Field shapes mirror `src/lib/types.ts`.

// The DTOs are only serialized until the engine fills them.
#![allow(dead_code)]

use serde::Serialize;

#[derive(Serialize)]
pub struct EngineStatus {
    connected: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameState {
    Installed,
    NotInstalled,
    Running,
    Queued,
    Failed,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    id: String,
    title: String,
    developer: String,
    genre: String,
    description: String,
    version: String,
    cover: String,
    state: GameState,
    playtime_minutes: u64,
    last_played: Option<String>,
    size_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferState {
    Active,
    Paused,
    Queued,
    Failed,
    Done,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
    id: String,
    game_id: String,
    title: String,
    state: TransferState,
    bytes_done: u64,
    bytes_total: u64,
    speed_bps: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSnapshot {
    id: String,
    game_id: String,
    title: String,
    label: String,
    created_at: String,
    size_bytes: u64,
    hash: String,
    conflict: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Serialize)]
pub struct LogLine {
    id: u64,
    at: String,
    level: LogLevel,
    source: String,
    message: String,
}

#[derive(Serialize)]
pub struct PlaytimeDay {
    date: String,
    minutes: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaytimeStats {
    days: Vec<PlaytimeDay>,
    total_minutes: u64,
}

#[tauri::command]
pub fn get_engine_status() -> EngineStatus {
    EngineStatus { connected: false }
}

#[tauri::command]
pub fn list_games() -> Vec<Game> {
    Vec::new()
}

#[tauri::command]
pub fn list_transfers() -> Vec<Transfer> {
    Vec::new()
}

#[tauri::command]
pub fn list_saves() -> Vec<SaveSnapshot> {
    Vec::new()
}

#[tauri::command]
pub fn list_logs() -> Vec<LogLine> {
    Vec::new()
}

#[tauri::command]
pub fn get_playtime_stats() -> PlaytimeStats {
    PlaytimeStats {
        days: Vec::new(),
        total_minutes: 0,
    }
}
