//! The identity against a real engine in a temp folder.

use std::error::Error;

use lapis_engine::{EngineConfig, StoreIdentity};
use uuid::Uuid;

use super::*;
use crate::identity::steam_id_from_account;

type Test = Result<(), Box<dyn Error>>;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, Box<dyn Error>> {
        let dir = std::env::temp_dir().join(format!("lapis-idstore-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn put_prefs(&self, text: &str) -> Result<(), Box<dyn Error>> {
        std::fs::create_dir_all(launcher_dir(&self.0))?;
        std::fs::write(prefs_file(&self.0), text)?;
        Ok(())
    }

    fn put_legacy(&self, text: &str) -> Result<(), Box<dyn Error>> {
        std::fs::create_dir_all(launcher_dir(&self.0))?;
        std::fs::write(legacy_file(&self.0), text)?;
        Ok(())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn open(scratch: &Scratch) -> Result<LapisEngine, Box<dyn Error>> {
    let (engine, _) = LapisEngine::open(EngineConfig::new(scratch.0.clone())).await?;
    Ok(engine)
}

fn legacy_json(name: &str, account: u32, language: &str) -> String {
    format!(
        r#"{{"accountName":"{name}","steamId64":"{}","language":"{language}","generated":false}}"#,
        steam_id_from_account(account)
    )
}

#[tokio::test]
async fn no_identity_makes_a_stored_default_that_stays() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let first = load_or_create(&engine, &scratch.0).await?;
    assert!(first.generated && first.account_name == "Player" && first.language == "english");
    let stored = engine.store_identity("steam").await?.ok_or("not stored")?;
    assert_eq!(stored.user_id, first.steam_id64);
    assert_eq!(stored.display_name, None);
    let second = load_or_create(&engine, &scratch.0).await?;
    assert_eq!(first, second);
    Ok(())
}

#[tokio::test]
async fn a_saved_identity_round_trips_through_the_engine_with_a_bcp47_language() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    let chosen = Identity {
        account_name: "Ada".to_owned(),
        steam_id64: steam_id_from_account(7).to_string(),
        language: "german".to_owned(),
        generated: false,
    };
    save(&engine, &scratch.0, &chosen).await?;
    assert_eq!(load_or_create(&engine, &scratch.0).await?, chosen);
    let stored = engine.store_identity("steam").await?.ok_or("not stored")?;
    assert_eq!(stored.display_name.as_deref(), Some("Ada"));
    assert_eq!(engine.host_language().await?.as_deref(), Some("de"));
    assert!(!prefs_file(&scratch.0).exists() && !legacy_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn the_old_file_moves_into_the_engine_and_is_deleted() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_legacy(&legacy_json("Grace", 9, "french"))?;
    let engine = open(&scratch).await?;
    let identity = load_or_create(&engine, &scratch.0).await?;
    assert_eq!(identity.account_name, "Grace");
    assert_eq!(identity.steam_id64, steam_id_from_account(9).to_string());
    assert_eq!(identity.language, "french");
    assert!(!legacy_file(&scratch.0).exists());
    assert_eq!(engine.host_language().await?.as_deref(), Some("fr"));
    let stored = engine.store_identity("steam").await?.ok_or("not stored")?;
    assert_eq!(stored.display_name.as_deref(), Some("Grace"));
    Ok(())
}

#[tokio::test]
async fn an_identity_the_engine_has_wins_over_the_old_file() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    engine
        .set_store_identity(StoreIdentity {
            platform: "steam".to_owned(),
            user_id: steam_id_from_account(3).to_string(),
            account_id: Some("3".to_owned()),
            display_name: Some("Engine".to_owned()),
        })
        .await?;
    scratch.put_legacy(&legacy_json("File", 9, "french"))?;
    let identity = load_or_create(&engine, &scratch.0).await?;
    assert_eq!(identity.account_name, "Engine");
    assert_eq!(identity.steam_id64, steam_id_from_account(3).to_string());
    assert_eq!(identity.language, "french");
    assert!(!legacy_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn a_bad_old_file_is_set_aside_and_a_default_made() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_legacy("not json")?;
    let engine = open(&scratch).await?;
    let identity = load_or_create(&engine, &scratch.0).await?;
    assert!(identity.generated);
    assert!(!legacy_file(&scratch.0).exists());
    assert!(launcher_dir(&scratch.0).join("identity.json.bad").exists());
    Ok(())
}

#[tokio::test]
async fn an_unknown_language_in_the_prefs_falls_back_to_english_and_the_file_goes() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_prefs(r#"{"language":"klingon"}"#)?;
    let engine = open(&scratch).await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "english"
    );
    assert_eq!(engine.host_language().await?, None);
    assert!(!prefs_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn an_unreadable_prefs_file_is_deleted_and_the_language_is_english() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_prefs("not json")?;
    let engine = open(&scratch).await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "english"
    );
    assert!(!prefs_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn a_prefs_path_that_cannot_be_removed_does_not_fail_the_identity() -> Test {
    let scratch = Scratch::new()?;
    std::fs::create_dir_all(prefs_file(&scratch.0).join("inner"))?;
    let engine = open(&scratch).await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "english"
    );
    assert!(prefs_file(&scratch.0).is_dir());
    Ok(())
}

#[tokio::test]
async fn the_old_prefs_language_moves_into_the_engine_once() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_prefs(r#"{"language":"french"}"#)?;
    let engine = open(&scratch).await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "french"
    );
    assert_eq!(engine.host_language().await?.as_deref(), Some("fr"));
    assert!(!prefs_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn a_language_the_engine_has_wins_over_the_old_prefs_file() -> Test {
    let scratch = Scratch::new()?;
    scratch.put_prefs(r#"{"language":"french"}"#)?;
    let engine = open(&scratch).await?;
    engine.set_host_language("ja").await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "japanese"
    );
    assert_eq!(engine.host_language().await?.as_deref(), Some("ja"));
    assert!(!prefs_file(&scratch.0).exists());
    Ok(())
}

#[tokio::test]
async fn a_host_language_that_is_not_a_steam_one_reads_as_the_nearest_or_english() -> Test {
    let scratch = Scratch::new()?;
    let engine = open(&scratch).await?;
    engine.set_host_language("es-MX").await?;
    assert_eq!(load_or_create(&engine, &scratch.0).await?.language, "latam");
    engine.set_host_language("xx").await?;
    assert_eq!(
        load_or_create(&engine, &scratch.0).await?.language,
        "english"
    );
    Ok(())
}
