//! What a new player starts with.

use serde_json::{Map, Value, json};

use super::EXTENSION;
use super::keep::object;
use crate::logic::discord_values::default_of;
use crate::state::State;

/// Turns “Browsing library” on once for a new player, as the launcher always has.
///
/// The engine fills in defaults, so a player's “no” cannot be told from never having chosen.
/// Only settings that are untouched as a whole are changed; anything else is left alone.
pub fn offer_browsing(s: &mut State) {
    if s.ui.discord_browsing_defaulted {
        return;
    }
    s.ask(
        |backend| async move {
            if backend.is_mock() {
                return Ok(false);
            }
            let dto = backend.extension_config(EXTENSION.into()).await?;
            let mut map = object(dto.value);
            if untouched(&map) {
                map.insert("browsing".into(), json!(true));
                let value = Value::Object(map);
                backend
                    .set_extension_config(EXTENSION.into(), value)
                    .await?;
            }
            Ok(true)
        },
        |s, done| {
            // Without the extension there is nothing to decide yet: ask again next time.
            if done == Ok(true) {
                s.ui.discord_browsing_defaulted = true;
                s.save_ui();
            }
        },
    );
}

pub(super) fn untouched(map: &Map<String, Value>) -> bool {
    map.iter().all(|(key, value)| *value == default_of(key))
}
