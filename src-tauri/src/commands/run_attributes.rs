//! Attributes of a run: what the launcher starts a game with, and changes while it runs.

use std::collections::BTreeMap;

use lapis_engine::EngineError;
use tauri::State;
use uuid::Uuid;

use crate::engine::EngineState;

/// The only key the launcher sends, and the only value it sends for it.
const PRIVATE_KEY: &str = "private";
const PRIVATE_ON: &str = "true";

/// What a launch may carry: `private: "true"` and nothing else. Never `private: "false"`;
/// a run that is not private simply has no attributes.
pub fn launch_attributes(requested: BTreeMap<String, String>) -> BTreeMap<String, String> {
    requested
        .into_iter()
        .filter(|(key, value)| key == PRIVATE_KEY && value == PRIVATE_ON)
        .collect()
}

#[tauri::command]
pub async fn run_attributes(
    state: State<'_, EngineState>,
    game_id: Uuid,
) -> Result<BTreeMap<String, String>, EngineError> {
    state.engine()?.run_attributes(game_id).await
}

/// Sets (`value`) or removes (`null`) attributes of a running game, all or nothing; resolves
/// to the attributes after the call.
#[tauri::command]
pub async fn set_run_attributes(
    state: State<'_, EngineState>,
    game_id: Uuid,
    changes: BTreeMap<String, Option<String>>,
) -> Result<BTreeMap<String, String>, EngineError> {
    state.engine()?.set_run_attributes(game_id, changes).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn only_private_true_is_sent() {
        let sent = launch_attributes(map(&[("private", "true"), ("other", "x")]));
        assert_eq!(sent, map(&[("private", "true")]));
    }

    #[test]
    fn private_false_sends_nothing() {
        assert!(launch_attributes(map(&[("private", "false")])).is_empty());
        assert!(launch_attributes(BTreeMap::new()).is_empty());
    }
}
