//! Named Discord presence profiles persisted in UI preferences.

use serde::{Deserialize, Serialize};

use super::discord_config::DiscordForm;
use super::discord_templates::apply_template;

/// Maximum profiles kept in preferences.
pub const MAX_PRESENCE_PROFILES: usize = 24;

/// One named Discord presence configuration (the editable `lapis-discord` form fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresenceProfile {
    pub name: String,
    #[serde(default)]
    pub(crate) form: DiscordForm,
}

impl PresenceProfile {
    /// Builds a profile from a label and form, trimming the label.
    pub(crate) fn new(name: impl Into<String>, form: DiscordForm) -> Self {
        Self {
            name: name.into().trim().to_owned(),
            form,
        }
    }

    /// True when the profile holds exactly `form` (ignoring the label).
    pub(crate) fn matches_form(&self, form: &DiscordForm) -> bool {
        self.form == *form
    }
}

/// A one-click built-in profile (id, display name, short description).
pub(crate) struct BuiltinProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub(crate) const BUILTIN_PROFILES: &[BuiltinProfile] = &[
    BuiltinProfile {
        id: "standard",
        name: "Standard",
        description: "Full card: status line, playtime, session timer, Lapis badge, party size, and browsing presence.",
    },
    BuiltinProfile {
        id: "streaming",
        name: "Streaming",
        description: "Full card tuned for sharing on stream: platform badge, playtime, clickable title, and line 1 in member lists.",
    },
    BuiltinProfile {
        id: "private",
        name: "Private",
        description: "Generic “Playing a game” with the Lapis logo; hides adult, unfocused, and idle games, and drops party, buttons, and timers.",
    },
];

/// Builds the form for a built-in profile, keeping the caller's rules and buttons.
pub(crate) fn builtin_form(id: &str, current: &DiscordForm) -> Option<(String, DiscordForm)> {
    let mut form = current.clone();
    match id {
        "standard" => {
            apply_template(&mut form, "full");
            Some(("Standard".to_owned(), form))
        }
        "streaming" => {
            apply_template(&mut form, "full");
            form.member_list = "line1".to_owned();
            form.small_image = "platform".to_owned();
            form.small_image_text = "Platform".to_owned();
            form.clickable = "title".to_owned();
            Some(("Streaming".to_owned(), form))
        }
        "private" => {
            apply_template(&mut form, "privacy-first");
            Some(("Private".to_owned(), form))
        }
        _ => None,
    }
}

/// Inserts or replaces a profile by case-insensitive name, ignoring blank names.
/// Returns `false` when the name is blank or the list is full.
pub(crate) fn upsert_profile(list: &mut Vec<PresenceProfile>, profile: PresenceProfile) -> bool {
    let name = profile.name.trim().to_owned();
    if name.is_empty() {
        return false;
    }
    let mut clean = profile;
    clean.name = name;
    if let Some(existing) = list
        .iter_mut()
        .find(|p| p.name.eq_ignore_ascii_case(&clean.name))
    {
        *existing = clean;
        return true;
    }
    if list.len() >= MAX_PRESENCE_PROFILES {
        return false;
    }
    list.push(clean);
    true
}

/// Removes the profile matching `name` case-insensitively.
pub(crate) fn remove_profile(list: &mut Vec<PresenceProfile>, name: &str) {
    list.retain(|p| !p.name.eq_ignore_ascii_case(name.trim()));
}

/// Finds the profile with `name` case-insensitively.
pub(crate) fn find_profile<'a>(
    list: &'a [PresenceProfile],
    name: &str,
) -> Option<&'a PresenceProfile> {
    list.iter()
        .find(|p| p.name.eq_ignore_ascii_case(name.trim()))
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::views::settings::discord_config::{DiscordButton, DiscordRule};

    #[test]
    fn profiles_upsert_by_name_and_remove() {
        let mut list = Vec::new();
        assert!(!upsert_profile(
            &mut list,
            PresenceProfile::new("  ", DiscordForm::default())
        ));
        let mut form = DiscordForm::default();
        form.privacy = "generic".to_owned();
        assert!(upsert_profile(
            &mut list,
            PresenceProfile::new(" Private ", form.clone())
        ));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Private");

        let mut updated = DiscordForm::default();
        updated.privacy = "off".to_owned();
        assert!(upsert_profile(
            &mut list,
            PresenceProfile::new("private", updated.clone())
        ));
        assert_eq!(list.len(), 1);
        assert!(find_profile(&list, "PRIVATE").is_some_and(|p| p.matches_form(&updated)));

        remove_profile(&mut list, "Private");
        assert!(list.is_empty());
    }

    #[test]
    fn upsert_respects_the_profile_limit() {
        let mut list = Vec::new();
        for index in 0..MAX_PRESENCE_PROFILES {
            assert!(upsert_profile(
                &mut list,
                PresenceProfile::new(format!("Profile {index}"), DiscordForm::default())
            ));
        }
        assert!(!upsert_profile(
            &mut list,
            PresenceProfile::new("One too many", DiscordForm::default())
        ));
        // Replacing an existing name still works when full.
        assert!(upsert_profile(
            &mut list,
            PresenceProfile::new("Profile 0", DiscordForm::default())
        ));
    }

    #[test]
    fn builtin_profiles_keep_rules_and_buttons_and_differ() {
        let mut current = DiscordForm::default();
        current.rules.push(DiscordRule {
            kind: "tag".into(),
            value: "NSFW".into(),
            privacy: "off".into(),
        });
        current.buttons = vec![DiscordButton::preset("website")];

        let standard = builtin_form("standard", &current);
        let streaming = builtin_form("streaming", &current);
        let private = builtin_form("private", &current);
        let (
            Some((standard_name, standard)),
            Some((streaming_name, streaming)),
            Some((private_name, private)),
        ) = (standard, streaming, private)
        else {
            panic!("built-in profiles must exist");
        };
        assert_eq!(standard_name, "Standard");
        assert_eq!(streaming_name, "Streaming");
        assert_eq!(private_name, "Private");
        for form in [&standard, &streaming, &private] {
            assert_eq!(form.rules.len(), 1);
            assert_eq!(form.buttons, vec![DiscordButton::preset("website")]);
        }
        assert_eq!(standard.privacy, "full");
        assert_eq!(streaming.small_image, "platform");
        assert_eq!(streaming.clickable, "title");
        assert_eq!(private.privacy, "generic");
        assert_eq!(private.small_image, "none");
        assert!(private.hide_adult);
        assert!(builtin_form("missing", &current).is_none());
    }
}
