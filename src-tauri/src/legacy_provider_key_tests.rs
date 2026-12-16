use std::error::Error;

use std::sync::Arc;

use lapis_engine::{EngineConfig, LapisEngine, MemorySecretStore, SecretStore};
use serde_json::{json, Value};
use uuid::Uuid;

use super::*;

type Test = Result<(), Box<dyn Error>>;

const KEY: &str = "0123456789ABCDEF0123456789abcdef";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-legacy-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn put(&self, text: &str) -> Result<PathBuf, Box<dyn Error>> {
        let path = config_path(&self.0);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, text)?;
        Ok(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn readonly(path: &Path, on: bool) -> Test {
    let mut permissions = std::fs::metadata(path)?.permissions();
    permissions.set_readonly(on);
    std::fs::set_permissions(path, permissions)?;
    Ok(())
}

#[test]
fn a_plain_setting_is_stored_a_secret_or_nothing_is_not() {
    let plain = json!({"properties": {"webApiKey": {"type": "string"}}});
    let secret = json!({"properties": {"webApiKey": {"type": "string", "format": "secret"}}});
    let other = json!({"properties": {"language": {"type": "string"}}});
    assert_eq!(plan(Some(&plain)), KeyPlan::Store);
    assert_eq!(plan(Some(&secret)), KeyPlan::Secret);
    assert_eq!(plan(Some(&other)), KeyPlan::Unsupported);
    assert_eq!(plan(Some(&json!({}))), KeyPlan::Unsupported);
    assert_eq!(plan(None), KeyPlan::Unsupported);
}

#[test]
fn a_valid_key_is_read() -> Test {
    let scratch = Scratch::new()?;
    scratch.put(&format!(r#"{{"webApiKey":"{KEY}"}}"#))?;
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    assert_eq!(key.0, KEY);
    assert_eq!(format!("{key:?}"), "SecretKey(<redacted>)");
    Ok(())
}

#[test]
fn a_bad_or_missing_key_or_file_is_nothing() -> Test {
    let scratch = Scratch::new()?;
    assert!(read_legacy(&scratch.0).is_none());
    for text in [
        r#"{"webApiKey":"short"}"#,
        r#"{"webApiKey":null}"#,
        r#"{"webApiKey":"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"}"#,
        r#"{}"#,
        "not json",
    ] {
        scratch.put(text)?;
        assert!(read_legacy(&scratch.0).is_none(), "{text}");
    }
    Ok(())
}

#[test]
fn a_read_only_file_is_read_too() -> Test {
    let scratch = Scratch::new()?;
    let path = scratch.put(&format!(r#"{{"webApiKey":"{KEY}"}}"#))?;
    readonly(&path, true)?;
    let found = read_legacy(&scratch.0).is_some();
    readonly(&path, false)?;
    assert!(found);
    Ok(())
}

/// A lapis-meta-steam stand-in: a manifest with a `configSchema` and no files.
fn install_steam(scratch: &Scratch, property: Value) -> Test {
    let folder = scratch.0.join("package");
    std::fs::create_dir_all(&folder)?;
    let manifest = json!({
        "schemaVersion": 2,
        "id": STEAM_EXTENSION,
        "version": "0.1.0",
        "kind": "MetadataProvider",
        "displayName": "Steam",
        "configSchema": {"type": "object", "properties": {
            "language": {"type": "string", "default": "en"},
            "webApiKey": property,
        }},
    });
    std::fs::write(folder.join("lapis-extension.json"), manifest.to_string())?;
    Ok(())
}

/// An engine over the scratch folder with its own in-memory keychain.
async fn open(
    scratch: &Scratch,
    property: Option<Value>,
) -> Result<(LapisEngine, Arc<MemorySecretStore>), Box<dyn Error>> {
    let secrets = Arc::new(MemorySecretStore::default());
    let mut config = EngineConfig::new(scratch.0.clone());
    config.secret_store = secrets.clone();
    let (engine, _) = LapisEngine::open(config).await?;
    if let Some(property) = property {
        install_steam(scratch, property)?;
        engine
            .install_extension_folder(&scratch.0.join("package"))
            .await?;
    }
    Ok((engine, secrets))
}

fn secret_property() -> Value {
    json!({"type": "string", "format": "secret"})
}

fn legacy(scratch: &Scratch) -> Result<(PathBuf, SecretKey), Box<dyn Error>> {
    let path = scratch.put(&format!(r#"{{"webApiKey":"{KEY}"}}"#))?;
    Ok((path, read_legacy(&scratch.0).ok_or("no key")?))
}

#[tokio::test]
async fn a_secret_schema_stores_the_key_in_the_keychain_and_deletes_the_file() -> Test {
    let scratch = Scratch::new()?;
    let (engine, secrets) = open(&scratch, Some(secret_property())).await?;
    let (path, key) = legacy(&scratch)?;
    let notice = migrate(&engine, &scratch.0, key).await;
    assert_eq!(notice, None);
    assert!(!path.exists());
    let config = engine.extension_config(STEAM_EXTENSION).await?;
    assert_eq!(config.secrets_set, vec!["/webApiKey".to_owned()]);
    assert!(config.value.get(KEY_MEMBER).is_none());
    let stored = secrets.get(&format!("lapis-extension/{STEAM_EXTENSION}"), "/webApiKey")?;
    assert_eq!(stored.as_deref(), Some(KEY));
    Ok(())
}

#[tokio::test]
async fn a_plain_schema_stores_the_key_in_the_config_and_deletes_the_file() -> Test {
    let scratch = Scratch::new()?;
    let (engine, _) = open(&scratch, Some(json!({"type": "string"}))).await?;
    let (path, key) = legacy(&scratch)?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    assert!(!path.exists());
    let config = engine.extension_config(STEAM_EXTENSION).await?;
    assert_eq!(config.value[KEY_MEMBER], KEY);
    assert!(config.secrets_set.is_empty());
    Ok(())
}

#[tokio::test]
async fn an_unavailable_keychain_keeps_the_file_and_tells_the_player_without_the_key() -> Test {
    let scratch = Scratch::new()?;
    let (engine, secrets) = open(&scratch, Some(secret_property())).await?;
    secrets.set_unavailable(true);
    let (path, key) = legacy(&scratch)?;
    let notice = migrate(&engine, &scratch.0, key).await.ok_or("no notice")?;
    assert_eq!(notice, RETRY_NOTICE);
    assert!(!notice.contains(KEY));
    assert!(path.exists());
    // The next start finds it again and, with a working keychain, keeps it.
    secrets.set_unavailable(false);
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    assert!(!path.exists());
    assert_eq!(
        engine
            .extension_config(STEAM_EXTENSION)
            .await?
            .secrets_set
            .len(),
        1
    );
    Ok(())
}

#[tokio::test]
async fn a_key_the_engine_already_holds_is_never_overwritten_and_the_old_one_goes() -> Test {
    let scratch = Scratch::new()?;
    let (engine, secrets) = open(&scratch, Some(secret_property())).await?;
    let newer = "ffffffffffffffffffffffffffffffff";
    engine
        .set_extension_config(STEAM_EXTENSION, json!({"webApiKey": newer}))
        .await?;
    let (path, key) = legacy(&scratch)?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    assert!(
        !path.exists(),
        "a key left there would come back once the setting is cleared"
    );
    let stored = secrets.get(&format!("lapis-extension/{STEAM_EXTENSION}"), "/webApiKey")?;
    assert_eq!(stored.as_deref(), Some(newer));
    Ok(())
}

#[tokio::test]
async fn without_a_setting_the_player_is_told_once_and_the_file_stays() -> Test {
    let scratch = Scratch::new()?;
    // No such extension is installed, so there is nowhere to put the key.
    let (engine, _) = open(&scratch, None).await?;
    let (path, key) = legacy(&scratch)?;
    let notice = migrate(&engine, &scratch.0, key).await;
    assert_eq!(notice.as_deref(), Some(NOTICE));
    assert!(!notice.unwrap_or_default().contains(KEY));
    assert!(path.exists());
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    assert!(path.exists());
    Ok(())
}

#[tokio::test]
async fn the_key_is_carried_over_once_the_extension_declares_the_secret() -> Test {
    let scratch = Scratch::new()?;
    let (engine, _) = open(&scratch, None).await?;
    let (path, key) = legacy(&scratch)?;
    assert!(migrate(&engine, &scratch.0, key).await.is_some());
    assert!(marker_path(&scratch.0).exists());
    install_steam(&scratch, secret_property())?;
    engine
        .install_extension_folder(&scratch.0.join("package"))
        .await?;
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    assert!(!path.exists());
    assert!(!marker_path(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn only_the_key_leaves_the_legacy_file_other_settings_stay() -> Test {
    let scratch = Scratch::new()?;
    let (engine, _) = open(&scratch, Some(secret_property())).await?;
    let path = scratch.put(&format!(r#"{{"webApiKey":"{KEY}","saveHints":false}}"#))?;
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    assert_eq!(migrate(&engine, &scratch.0, key).await, None);
    let left: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    assert_eq!(left, json!({"saveHints": false}));
    assert!(read_legacy(&scratch.0).is_none());
    Ok(())
}
