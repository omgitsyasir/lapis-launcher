use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;

use super::*;

fn real() -> Result<PathBuf, EngineError> {
    Ok(PathBuf::from("real"))
}

fn never() -> Result<PathBuf, EngineError> {
    Err(engine_error(
        "internal",
        "the real folder must not be asked for",
    ))
}

fn env_map(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
    let map: HashMap<String, OsString> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), OsString::from(v)))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn debug_build_opens_the_requested_folder() {
    let picked = pick_data_dir(Some("scratch".into()), true, never);
    assert_eq!(picked.ok(), Some(PathBuf::from("scratch")));
}

#[test]
fn release_build_refuses_a_set_override_without_touching_the_real_folder() {
    let picked = pick_data_dir(Some("scratch".into()), false, never);
    let error = picked.err().map(|e| e.message).unwrap_or_default();
    assert!(error.contains(OVERRIDE_VAR), "{error}");
    assert!(error.contains("untouched"), "{error}");
}

#[test]
fn no_override_opens_the_real_folder_in_either_build() {
    assert_eq!(
        pick_data_dir(None, true, real).ok(),
        Some(PathBuf::from("real"))
    );
    assert_eq!(
        pick_data_dir(None, false, real).ok(),
        Some(PathBuf::from("real"))
    );
}

#[test]
fn an_empty_override_counts_as_unset() {
    assert_eq!(
        pick_data_dir(Some("".into()), false, real).ok(),
        Some(PathBuf::from("real"))
    );
}

#[test]
fn default_app_data_dir_resolves_for_current_os() {
    if cfg!(target_os = "windows") {
        let local = default_app_data_dir_from(env_map(&[
            ("LOCALAPPDATA", r"C:\Users\Test\AppData\Local"),
            ("APPDATA", r"C:\Users\Test\AppData\Roaming"),
        ]));
        assert_eq!(
            local.ok(),
            Some(PathBuf::from(r"C:\Users\Test\AppData\Local").join(APP_IDENTIFIER))
        );
        let fallback = default_app_data_dir_from(env_map(&[
            ("LOCALAPPDATA", ""),
            ("APPDATA", r"C:\Users\Test\AppData\Roaming"),
        ]));
        assert_eq!(
            fallback.ok(),
            Some(PathBuf::from(r"C:\Users\Test\AppData\Roaming").join(APP_IDENTIFIER))
        );
        assert!(default_app_data_dir_from(env_map(&[])).is_err());
    } else if cfg!(target_os = "macos") {
        let mac = default_app_data_dir_from(env_map(&[("HOME", "/Users/test")]));
        assert_eq!(
            mac.ok(),
            Some(
                PathBuf::from("/Users/test")
                    .join("Library")
                    .join("Application Support")
                    .join(APP_IDENTIFIER)
            )
        );
        assert!(default_app_data_dir_from(env_map(&[("HOME", "")])).is_err());
    } else {
        let xdg = default_app_data_dir_from(env_map(&[
            ("XDG_DATA_HOME", "/xdg"),
            ("HOME", "/home/test"),
        ]));
        assert_eq!(xdg.ok(), Some(PathBuf::from("/xdg").join(APP_IDENTIFIER)));
        let home = default_app_data_dir_from(env_map(&[
            ("XDG_DATA_HOME", ""),
            ("HOME", "/home/test"),
        ]));
        assert_eq!(
            home.ok(),
            Some(
                PathBuf::from("/home/test")
                    .join(".local")
                    .join("share")
                    .join(APP_IDENTIFIER)
            )
        );
        assert!(default_app_data_dir_from(env_map(&[])).is_err());
    }
}
