//! What the uninstall dialog sends, and the engine options it stands for.

use lapis_engine::UninstallOptions;
use serde::{Deserialize, Serialize};

/// The things the player can tick. Caches and extra folders are never offered.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UninstallChoice {
    #[serde(default)]
    pub files: bool,
    #[serde(default)]
    pub saves: bool,
    #[serde(default)]
    pub snapshots: bool,
    #[serde(default)]
    pub media: bool,
    #[serde(default)]
    pub remove_record: bool,
    #[serde(default)]
    pub allow_adopted: bool,
}

pub fn to_options(choice: &UninstallChoice) -> UninstallOptions {
    UninstallOptions {
        files: choice.files,
        saves: choice.saves,
        // Profiles live in the install folder, so they go with it.
        config_profiles: choice.files,
        caches: false,
        snapshots: choice.snapshots,
        media: choice.media,
        remove_record: choice.remove_record,
        allow_adopted: choice.allow_adopted,
        extra_cache_dirs: Vec::new(),
        prefix: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_ticked_is_nothing_removed() {
        assert_eq!(
            to_options(&UninstallChoice::default()),
            UninstallOptions::default()
        );
    }

    #[test]
    fn files_bring_profiles_and_adopted_is_only_what_was_ticked() {
        let options = to_options(&UninstallChoice {
            files: true,
            ..Default::default()
        });
        assert!(options.files && options.config_profiles);
        assert!(!options.allow_adopted && !options.caches && options.extra_cache_dirs.is_empty());
    }

    #[test]
    fn record_only_deletes_nothing_else() {
        let options = to_options(&UninstallChoice {
            remove_record: true,
            ..Default::default()
        });
        assert!(options.remove_record);
        assert!(!options.files && !options.config_profiles && !options.saves);
        assert!(!options.snapshots && !options.media && !options.caches && !options.allow_adopted);
    }

    #[test]
    fn unknown_fields_are_refused() {
        assert!(serde_json::from_str::<UninstallChoice>(r#"{"caches":true}"#).is_err());
        assert!(serde_json::from_str::<UninstallChoice>(r#"{"files":true}"#).is_ok());
    }
}
