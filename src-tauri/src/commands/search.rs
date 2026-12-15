//! Searching a metadata provider's catalogue, for Search and discovery. The provider is the
//! one the window names (its namespace), else the first the engine registry lists.

use lapis_engine::{EngineError, SearchResult, TagCatalog};
use tauri::State;

use crate::engine::EngineState;
use crate::metadata_provider::resolve;

#[tauri::command]
pub async fn search_games(
    state: State<'_, EngineState>,
    query: String,
    limit: u32,
    provider: Option<String>,
) -> Result<SearchResult, EngineError> {
    let engine = state.engine()?;
    let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
    engine.search_games(&namespace, &query, limit).await
}

#[tauri::command]
pub async fn discover_tags(
    state: State<'_, EngineState>,
    provider: Option<String>,
) -> Result<TagCatalog, EngineError> {
    let engine = state.engine()?;
    let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
    engine.discover_tags(&namespace).await
}

#[tauri::command]
pub async fn list_by_tag(
    state: State<'_, EngineState>,
    tag_id: String,
    limit: u32,
    provider: Option<String>,
) -> Result<SearchResult, EngineError> {
    let engine = state.engine()?;
    let namespace = resolve(&engine.registry().await?, provider.as_deref())?;
    engine.list_by_tag(&namespace, &tag_id, limit).await
}
