//! Named Steam emulator identity profiles persisted in UI preferences.

use lapis_launcher_core::Identity;
use serde::{Deserialize, Serialize};

/// Maximum profiles kept in preferences.
pub const MAX_IDENTITY_PROFILES: usize = 24;

/// One named identity: account name, Steam64 ID and Steam language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityProfile {
    pub name: String,
    pub account_name: String,
    pub steam_id64: String,
    pub language: String,
}

impl IdentityProfile {
    /// Builds a profile from a label and identity values.
    pub fn from_identity(name: impl Into<String>, identity: &Identity) -> Self {
        Self {
            name: name.into().trim().to_owned(),
            account_name: identity.account_name.trim().to_owned(),
            steam_id64: identity.steam_id64.trim().to_owned(),
            language: identity.language.trim().to_owned(),
        }
    }

    /// The backend identity this profile applies. Validation happens in the backend.
    pub fn to_identity(&self) -> Identity {
        Identity {
            account_name: self.account_name.clone(),
            steam_id64: self.steam_id64.clone(),
            language: self.language.clone(),
            generated: false,
        }
    }

    /// Whether this profile holds the same values as `identity`.
    pub fn matches_identity(&self, identity: &Identity) -> bool {
        self.account_name == identity.account_name
            && self.steam_id64 == identity.steam_id64
            && self.language == identity.language
    }

    /// Shortened Steam64 display (`…1234`).
    pub fn short_steam_id(&self) -> String {
        short_steam_id(&self.steam_id64)
    }
}

/// Shortens a Steam64 ID for compact display.
pub fn short_steam_id(id: &str) -> String {
    let trimmed = id.trim();
    let count = trimmed.chars().count();
    if count <= 8 {
        return trimmed.to_owned();
    }
    let tail: String = trimmed
        .chars()
        .skip(count.saturating_sub(6))
        .collect::<String>();
    format!("…{tail}")
}

/// Inserts or replaces a profile by case-insensitive name, ignoring blank names.
/// Returns `false` when the name is blank or the list is full.
pub fn upsert_profile(list: &mut Vec<IdentityProfile>, profile: IdentityProfile) -> bool {
    let name = profile.name.trim().to_owned();
    if name.is_empty() {
        return false;
    }
    let mut clean = profile;
    clean.name = name;
    clean.account_name = clean.account_name.trim().to_owned();
    clean.steam_id64 = clean.steam_id64.trim().to_owned();
    if let Some(existing) = list
        .iter_mut()
        .find(|p| p.name.eq_ignore_ascii_case(&clean.name))
    {
        *existing = clean;
        return true;
    }
    if list.len() >= MAX_IDENTITY_PROFILES {
        return false;
    }
    list.push(clean);
    true
}

/// Removes the profile matching `name` case-insensitively.
pub fn remove_profile(list: &mut Vec<IdentityProfile>, name: &str) {
    list.retain(|p| !p.name.eq_ignore_ascii_case(name.trim()));
}

/// Finds the profile with `name` case-insensitively.
pub fn find_profile<'a>(list: &'a [IdentityProfile], name: &str) -> Option<&'a IdentityProfile> {
    list.iter()
        .find(|p| p.name.eq_ignore_ascii_case(name.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(name: &str, id: &str, lang: &str) -> Identity {
        Identity {
            account_name: name.to_owned(),
            steam_id64: id.to_owned(),
            language: lang.to_owned(),
            generated: false,
        }
    }

    #[test]
    fn profiles_round_trip_to_backend_identity() {
        let source = ident("Ayla", "76561198000000001", "english");
        let profile = IdentityProfile::from_identity("Main", &source);
        assert_eq!(profile.to_identity(), source);
        assert!(profile.matches_identity(&source));
        assert_eq!(short_steam_id("76561198000000001"), "…000001");
        assert_eq!(short_steam_id("1234"), "1234");
        assert_eq!(profile.short_steam_id(), "…000001");
    }

    #[test]
    fn upsert_updates_by_name_and_removal_ignores_case() {
        let mut list = Vec::new();
        assert!(!upsert_profile(
            &mut list,
            IdentityProfile::from_identity("  ", &ident("A", "76561198000000001", "english"))
        ));
        let mut p =
            IdentityProfile::from_identity("Deck", &ident("A", "76561198000000001", "english"));
        assert!(upsert_profile(&mut list, p.clone()));
        p.account_name = "B".to_owned();
        p.steam_id64 = "76561198000000002".to_owned();
        assert!(upsert_profile(&mut list, p));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].account_name, "B");
        assert!(list.iter().any(|p| p.matches_identity(&ident(
            "B",
            "76561198000000002",
            "english"
        ))));
        assert!(find_profile(&list, "deck").is_some());
        remove_profile(&mut list, "DECK");
        assert!(list.is_empty());
    }

    #[test]
    fn profile_list_is_capped() {
        let mut list = Vec::new();
        for i in 0..(MAX_IDENTITY_PROFILES + 2) {
            upsert_profile(
                &mut list,
                IdentityProfile::from_identity(
                    format!("p{i}"),
                    &ident("n", "76561198000000001", "english"),
                ),
            );
        }
        assert_eq!(list.len(), MAX_IDENTITY_PROFILES);
    }
}
