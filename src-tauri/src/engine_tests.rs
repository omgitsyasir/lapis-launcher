use std::error::Error;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lapis_engine::{EngineConfig, MemorySecretStore, SaveManifestConfig, SecretStore};

use super::{data_dir, engine_config, sandbox};

type Test = Result<(), Box<dyn Error>>;
type Keychain = Arc<MemorySecretStore>;

fn config(bundled: Option<PathBuf>) -> EngineConfig {
    let memory = Arc::new(MemorySecretStore::default());
    engine_config(PathBuf::from("data"), bundled, memory, None)
}

#[test]
fn the_data_dir_wrapper_keeps_the_release_guard() {
    let app = tauri::test::mock_app();
    let refused = data_dir(app.handle(), Some("scratch".into()), false);
    assert!(refused.is_err(), "opened {:?}", refused.ok());
    let honoured = data_dir(app.handle(), Some("scratch".into()), true);
    assert_eq!(honoured.ok(), Some(PathBuf::from("scratch")));
}

#[test]
fn the_manifest_is_matched_against_steam_ids_only() {
    let config = config(None);
    let defaults = SaveManifestConfig::default();
    assert_eq!(config.save_manifest.id_namespaces, vec!["steam".to_owned()]);
    assert_eq!(config.save_manifest.url, defaults.url);
    assert_eq!(config.save_manifest.max_age, defaults.max_age);
}

#[test]
fn the_bundled_folder_is_passed_through() {
    let bundled = PathBuf::from("resources/extensions");
    let with = config(Some(bundled.clone()));
    assert_eq!(with.bundled_extensions_dir, Some(bundled));
    assert!(config(None).bundled_extensions_dir.is_none());
}

/// Writes the user key through the engine's keychain and returns the one underneath.
fn keychain_after_a_write(sandbox: Option<&Path>) -> Result<Keychain, Box<dyn Error>> {
    let memory = Arc::new(MemorySecretStore::default());
    let config = engine_config(PathBuf::from("data"), None, memory.clone(), sandbox);
    config
        .secret_store
        .set("lapis-identity", "user-key", "value")?;
    Ok(memory)
}

#[test]
fn a_sandbox_data_folder_scopes_the_keychain() -> Test {
    let dir = Path::new("scratch");
    let set = Some(OsStr::new("scratch"));
    let default = Some(Path::new("app-data"));
    assert_eq!(sandbox(dir, default, set, true), Some(dir));
    // Without a known default folder, a redirected run stays apart.
    assert_eq!(sandbox(dir, None, set, true), Some(dir));
    let memory = keychain_after_a_write(sandbox(dir, default, set, true))?;
    assert_eq!(memory.get("lapis-identity", "user-key")?, None);
    Ok(())
}

#[test]
fn the_default_folder_named_by_the_variable_is_not_a_sandbox() -> Test {
    // Made-up folders, then one of this crate's own for the file system's answer. Nothing is
    // written to disk.
    let made_up = std::path::absolute("made-up/dev.lapis.launcher")?;
    let existing = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for default in [made_up, existing] {
        let name = default.file_name().ok_or("no folder name")?;
        let parent = default.parent().ok_or("no parent folder")?;
        let mut spellings = vec![
            default.clone(),
            parent.join(name).join(""),
            parent.join(".").join(name),
            default.join("..").join(name),
            parent.join("absent").join("..").join(name),
        ];
        let here = std::env::current_dir()?;
        if let Ok(relative) = default.strip_prefix(here) {
            spellings.push(relative.to_path_buf());
        }
        if cfg!(windows) {
            let text = default.to_str().ok_or("not text")?;
            spellings.push(PathBuf::from(text.to_uppercase()));
            spellings.push(PathBuf::from(text.replace('\\', "/")));
        }
        for dir in &spellings {
            let set = Some(dir.as_os_str());
            let scoped = sandbox(dir, Some(&default), set, true);
            assert_eq!(scoped, None, "{}", dir.display());
        }
        // A folder inside it, or beside it, is still a sandbox.
        for dir in [default.join("copy"), parent.join("copy")] {
            let set = Some(dir.as_os_str());
            let scoped = sandbox(&dir, Some(&default), set, true);
            assert_eq!(scoped, Some(dir.as_path()));
        }
    }
    Ok(())
}

#[test]
fn no_scope_keeps_the_plain_store() -> Test {
    let dir = Path::new("data");
    // The default folder, an empty variable and a release build.
    assert_eq!(sandbox(dir, Some(dir), None, true), None);
    assert_eq!(sandbox(dir, Some(dir), Some(OsStr::new("")), true), None);
    let set = Some(OsStr::new("data"));
    assert_eq!(sandbox(dir, None, set, false), None);
    let memory = keychain_after_a_write(None)?;
    let kept = memory.get("lapis-identity", "user-key")?;
    assert_eq!(kept.as_deref(), Some("value"));
    Ok(())
}
