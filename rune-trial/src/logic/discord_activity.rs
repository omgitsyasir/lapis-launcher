//! What a previewed card is made of.

use serde_json::{Map, Value};

/// How the game's own report is used: options the form does not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewOptions {
    pub steam_fields: String,
    pub steam_keys: Vec<String>,
    pub unresolved: String,
    pub fallback_text: String,
}

impl PreviewOptions {
    /// Reads them from the settings in effect.
    pub fn of(map: &Map<String, Value>) -> Self {
        let text = |key: &str, other: &str| {
            let text = map.get(key).and_then(Value::as_str);
            text.unwrap_or(other).to_owned()
        };
        let keys = map.get("steamKeys").and_then(Value::as_array);
        let keys = keys.into_iter().flatten().filter_map(Value::as_str);
        Self {
            steam_fields: text("steamFields", "status"),
            steam_keys: keys.map(str::to_owned).collect(),
            unresolved: text("unresolved", "fallback"),
            fallback_text: text("fallbackText", "In game"),
        }
    }
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self::of(&Map::new())
    }
}

/// Which of a game's artworks a picture is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    Cover,
    Hero,
    Icon,
    Logo,
}

/// A picture on the card: a game's artwork on the web, or an image uploaded to the
/// Discord application, named by its key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreviewImage {
    pub value: String,
    pub art: Option<Art>,
    pub text: Option<String>,
}

impl PreviewImage {
    pub fn asset(key: &str, text: Option<String>) -> Self {
        Self {
            value: key.to_owned(),
            art: None,
            text,
        }
    }
}

/// One rendered button under the preview card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewButton {
    pub label: String,
    pub url: String,
}

/// The activity the extension would send for the current form and preview facts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PreviewOutput {
    pub privacy: String,
    pub hidden_reason: Option<String>,
    pub member_line: String,
    pub activity_name: String,
    pub details: Option<String>,
    pub state: Option<String>,
    pub timer_seconds: Option<u64>,
    pub large_image: PreviewImage,
    pub small_image: Option<PreviewImage>,
    pub party: Option<(u32, u32)>,
    pub buttons: Vec<PreviewButton>,
    pub skipped_buttons: Vec<String>,
    pub matched_rules: Vec<String>,
    pub flash: Option<String>,
    pub clickable: Vec<&'static str>,
    pub browsing: bool,
}
