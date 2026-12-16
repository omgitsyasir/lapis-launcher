use std::path::PathBuf;

use lapis_engine::SaveManifestConfig;

use super::engine_config;

#[test]
fn the_manifest_is_matched_against_steam_ids_only() {
    let config = engine_config(PathBuf::from("data"), None);
    let defaults = SaveManifestConfig::default();
    assert_eq!(config.save_manifest.id_namespaces, vec!["steam".to_owned()]);
    assert_eq!(config.save_manifest.url, defaults.url);
    assert_eq!(config.save_manifest.max_age, defaults.max_age);
}

#[test]
fn the_bundled_folder_is_passed_through() {
    let bundled = PathBuf::from("resources/extensions");
    let config = engine_config(PathBuf::from("data"), Some(bundled.clone()));
    assert_eq!(config.bundled_extensions_dir, Some(bundled));
    assert!(engine_config(PathBuf::from("data"), None)
        .bundled_extensions_dir
        .is_none());
}
