//! Searching the metadata provider's catalogue, for Search and discovery.

use lapis_engine::{EngineError, SearchResult, TagCatalog};
use tauri::State;

use crate::engine::EngineState;

const NAMESPACE: &str = "steam";

#[tauri::command]
pub async fn search_games(
    state: State<'_, EngineState>,
    query: String,
    limit: u32,
) -> Result<SearchResult, EngineError> {
    state.engine()?.search_games(NAMESPACE, &query, limit).await
}

#[tauri::command]
pub async fn discover_tags(state: State<'_, EngineState>) -> Result<TagCatalog, EngineError> {
    state.engine()?.discover_tags(NAMESPACE).await
}

#[tauri::command]
pub async fn list_by_tag(
    state: State<'_, EngineState>,
    tag_id: String,
    limit: u32,
) -> Result<SearchResult, EngineError> {
    state.engine()?.list_by_tag(NAMESPACE, &tag_id, limit).await
}
