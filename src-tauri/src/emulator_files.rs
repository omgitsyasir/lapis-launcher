//! The `steam_settings/` files the Steam emulator reads, written beside each library it
//! replaces. Pure: text in, text out.
//!
//! `[user::saves]` is never written, so the emulator keeps its saves in its own folder and
//! the install's tree hash is the same after the game exits.

use lapis_engine::{EngineError, OverlayBinding, OverlayTextFile};
use serde::Serialize;

use crate::identity::Identity;
use crate::library_edit::error;

/// The most one file may hold. Equals lapis-engine v0.1.0-beta.6 `overlays.rs`
/// `MAX_EXTRA_BYTES`: the engine rejects the whole binding above it, so this cannot be raised
/// without a core change.
const MAX_FILE_BYTES: usize = 256 * 1024;
pub const SETTINGS: &str = "steam_settings";
const APP_ID_FILE: &str = "steam_appid.txt";

pub struct EmulatorInputs {
    pub app_id: String,
    pub identity: Identity,
    /// Owned DLC as (app id, name); only Steam ones.
    pub owned_dlc: Vec<(String, String)>,
    /// (api name, display name, description, hidden)
    pub achievements: Vec<(String, String, Option<String>, bool)>,
    /// Folders relative to the game, `/`-separated, empty for the root.
    pub dirs: Vec<String>,
}

pub struct Generated {
    pub files: Vec<OverlayTextFile>,
    pub notes: Vec<String>,
}

#[derive(Serialize)]
struct Definition<'a> {
    name: &'a str,
    #[serde(rename = "displayName")]
    display_name: &'a str,
    description: &'a str,
    hidden: &'static str,
    icon: &'static str,
    icongray: &'static str,
}

/// `123` of `<namespace>:123`; another namespace has no app id.
pub fn app_id_from_canonical(canonical: &str, namespace: &str) -> Option<String> {
    let id = canonical.strip_prefix(namespace)?.strip_prefix(':')?;
    valid_app_id(id).then(|| id.to_owned())
}

pub fn valid_app_id(id: &str) -> bool {
    (1..=10).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.bytes().any(|b| b != b'0')
}

/// The app id a binding was made with, read back from its files.
pub fn app_id_of(binding: &OverlayBinding) -> Option<String> {
    let suffix = format!("{SETTINGS}/{APP_ID_FILE}");
    binding
        .extra_files
        .iter()
        .find(|f| f.path == suffix || f.path.ends_with(&format!("/{suffix}")))
        .map(|f| f.text.trim().to_owned())
        .filter(|id| valid_app_id(id))
}

fn clean(name: &str) -> String {
    let kept: String = name
        .chars()
        .filter(|c| !c.is_control() && *c != '=')
        .collect();
    kept.trim().to_owned()
}

fn app_ini(dlc: &[(String, String)]) -> String {
    let mut text = String::from("[app::dlcs]\nunlock_all=0\n");
    for (id, name) in dlc {
        text.push_str(&format!("{id}={}\n", clean(name)));
    }
    text
}

fn user_ini(identity: &Identity) -> String {
    format!(
        "[user::general]\naccount_name={}\naccount_steamid={}\nlanguage={}\n",
        identity.account_name, identity.steam_id64, identity.language
    )
}

/// What `achievements.json` could be made to fit.
enum Fitted {
    /// Written as is, pretty or compact.
    Whole(String),
    /// Written with every description left out.
    NoDescriptions(String),
    Dropped,
}

fn definitions(inputs: &EmulatorInputs, descriptions: bool) -> Vec<Definition<'_>> {
    inputs
        .achievements
        .iter()
        .map(|(name, display, description, hidden)| Definition {
            name,
            display_name: display,
            description: if descriptions {
                description.as_deref().unwrap_or("")
            } else {
                ""
            },
            hidden: if *hidden { "1" } else { "0" },
            icon: "",
            icongray: "",
        })
        .collect()
}

/// Pretty JSON, else compact, else compact without descriptions, else nothing.
fn fit_achievements(inputs: &EmulatorInputs) -> Option<Fitted> {
    if inputs.achievements.is_empty() {
        return None;
    }
    let full = definitions(inputs, true);
    let fits = |text: &String| text.len() <= MAX_FILE_BYTES;
    if let Some(text) = serde_json::to_string_pretty(&full).ok().filter(fits) {
        return Some(Fitted::Whole(text));
    }
    if let Some(text) = serde_json::to_string(&full).ok().filter(fits) {
        return Some(Fitted::Whole(text));
    }
    let bare = definitions(inputs, false);
    Some(match serde_json::to_string(&bare).ok().filter(fits) {
        Some(text) => Fitted::NoDescriptions(text),
        None => Fitted::Dropped,
    })
}

/// A note for a binding that has achievements to report but no `achievements.json`.
pub fn binding_notes(files: &[OverlayTextFile], achievement_count: usize) -> Vec<String> {
    let name = format!("{SETTINGS}/achievements.json");
    let has_file = files
        .iter()
        .any(|f| f.path == name || f.path.ends_with(&format!("/{name}")));
    if achievement_count == 0 || has_file {
        return Vec::new();
    }
    vec![format!(
        "{achievement_count} achievements are too many for the emulator's 256 KiB file limit; \
         unlocks are still reported, but names and descriptions are not."
    )]
}

pub fn generate(inputs: &EmulatorInputs) -> Result<Generated, EngineError> {
    if !valid_app_id(&inputs.app_id) {
        return Err(error(
            "emulator.invalidAppId",
            "A Steam app id is 1 to 10 digits.",
        ));
    }
    let dlc: Vec<(String, String)> = inputs
        .owned_dlc
        .iter()
        .filter(|(id, _)| valid_app_id(id))
        .cloned()
        .collect();
    let mut notes = Vec::new();
    let achievements = match fit_achievements(inputs) {
        Some(Fitted::Whole(text)) => Some(text),
        Some(Fitted::NoDescriptions(text)) => {
            notes.push(
                "Achievement descriptions were left out so the list fits the emulator's 256 KiB file limit."
                    .to_owned(),
            );
            Some(text)
        }
        Some(Fitted::Dropped) => {
            notes.push(format!(
                "{} achievements are too many for the emulator's 256 KiB file limit; unlocks are still reported, but names and descriptions are not.",
                inputs.achievements.len()
            ));
            None
        }
        None => None,
    };
    let mut files = Vec::new();
    for dir in &inputs.dirs {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let mut add = |name: &str, text: String| {
            files.push(OverlayTextFile {
                path: format!("{prefix}{SETTINGS}/{name}"),
                text,
            });
        };
        add(APP_ID_FILE, format!("{}\n", inputs.app_id));
        add("configs.user.ini", user_ini(&inputs.identity));
        add("configs.app.ini", app_ini(&dlc));
        if let Some(text) = &achievements {
            add("achievements.json", text.clone());
        }
    }
    Ok(Generated { files, notes })
}

#[cfg(test)]
#[path = "emulator_files_tests.rs"]
mod tests;
