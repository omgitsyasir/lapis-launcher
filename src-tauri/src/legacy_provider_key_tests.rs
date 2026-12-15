use std::error::Error;

use lapis_engine::{EngineConfig, LapisEngine};
use serde_json::json;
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
fn a_read_only_file_is_the_engines_and_never_legacy() -> Test {
    let scratch = Scratch::new()?;
    let path = scratch.put(&format!(r#"{{"webApiKey":"{KEY}"}}"#))?;
    readonly(&path, true)?;
    let found = read_legacy(&scratch.0).is_some();
    readonly(&path, false)?;
    assert!(!found);
    Ok(())
}

#[tokio::test]
async fn the_legacy_file_is_deleted_and_the_player_told_when_the_key_cannot_be_kept() -> Test {
    let scratch = Scratch::new()?;
    let path = scratch.put(&format!(r#"{{"webApiKey":"{KEY}"}}"#))?;
    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.0.clone())).await?;
    let key = read_legacy(&scratch.0).ok_or("no key")?;
    // No such extension is installed, so there is nowhere to put the key.
    let notice = migrate(&engine, &scratch.0, key).await;
    assert_eq!(notice.as_deref(), Some(NOTICE));
    assert!(!path.exists());
    assert!(!notice.unwrap_or_default().contains(KEY));
    Ok(())
}
