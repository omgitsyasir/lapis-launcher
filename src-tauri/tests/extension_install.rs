//! Installing and updating extensions against a real engine in a temp folder, a fake release
//! source and zips signed in the test with a throwaway key. No network.

mod support;

use std::sync::Arc;

use lapis_engine::{ApprovalState, InstalledExtension, LapisEngine, UpdateOptions};
use lapis_launcher_lib::extension_install::{
    check_zip_path, ensure_enableable, fingerprint, InstallSourceDto,
};
use support::{open, pack_zip, test_key, write_zip, FakeReleases, Scratch, Test, EXT_ID, PROVIDES};

fn source(prefix: &str) -> InstallSourceDto {
    InstallSourceDto {
        repo: "owner/repo".to_owned(),
        tag: None,
        tag_prefix: Some(prefix.to_owned()),
    }
}

async fn install(
    engine: &LapisEngine,
    dto: &InstallSourceDto,
) -> Result<InstalledExtension, Box<dyn std::error::Error>> {
    Ok(engine.install_extension(&dto.repo(), dto.options()).await?)
}

/// Whether the registry offers the test extension's capability.
async fn offered(engine: &LapisEngine) -> Result<bool, Box<dyn std::error::Error>> {
    let registry = engine.registry().await?;
    Ok(registry
        .acquisition
        .iter()
        .any(|c| c.extension_id == EXT_ID))
}

async fn current(engine: &LapisEngine) -> Result<InstalledExtension, Box<dyn std::error::Error>> {
    let overview = engine.extensions().await?;
    overview
        .extensions
        .into_iter()
        .find(|e| e.id == EXT_ID)
        .ok_or_else(|| "the extension is not installed".into())
}

async fn enable_refused(engine: &LapisEngine) -> Result<bool, Box<dyn std::error::Error>> {
    let overview = engine.extensions().await?;
    Ok(ensure_enableable(&overview, EXT_ID, true)
        .err()
        .is_some_and(|e| e.code == "extension.notUsable"))
}

async fn with_engine<F, Fut>(releases: Arc<FakeReleases>, body: F) -> Test
where
    F: FnOnce(LapisEngine, Scratch) -> Fut,
    Fut: std::future::Future<Output = (LapisEngine, Scratch, Test)>,
{
    let scratch = Scratch::new()?;
    let engine = open(&scratch, &releases).await?;
    let (engine, _scratch, outcome) = body(engine, scratch).await;
    engine.shutdown().await;
    outcome
}

#[tokio::test(flavor = "multi_thread")]
async fn prefixed_install_is_untrusted_and_cannot_be_enabled() -> Test {
    let releases = Arc::new(FakeReleases::default());
    releases.publish("alpha-1.0.0", pack_zip("1.0.0")?)?;
    releases.publish("beta-2.0.0", pack_zip("2.0.0")?)?;
    with_engine(releases, |engine, scratch| async move {
        let outcome = async {
            let installed = install(&engine, &source("alpha-")).await?;
            assert_eq!(
                installed.version, "1.0.0",
                "the alpha tag, not the newer beta"
            );
            assert_eq!(installed.provides, vec![PROVIDES.to_owned()]);
            let now = current(&engine).await?;
            assert!(!now.enabled);
            assert_eq!(now.approval, ApprovalState::Refused);
            assert!(enable_refused(&engine).await?);
            assert!(!offered(&engine).await?);
            Ok(())
        }
        .await;
        (engine, scratch, outcome)
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn trust_then_approve_then_enable_offers_the_capability() -> Test {
    let releases = Arc::new(FakeReleases::default());
    releases.publish("v1.0.0", pack_zip("1.0.0")?)?;
    with_engine(releases, |engine, scratch| async move {
        let outcome = async {
            let installed = install(&engine, &source("")).await?;
            let key = installed.publisher_key.clone().ok_or("no publisher key")?;
            assert_eq!(key, test_key()?.0);
            engine.trust_publisher(&key, "Test publisher").await?;
            assert_eq!(current(&engine).await?.approval, ApprovalState::Needed);
            assert!(enable_refused(&engine).await?);
            engine.approve(EXT_ID, &installed.version).await?;
            assert_eq!(current(&engine).await?.approval, ApprovalState::Approved);
            let overview = engine.extensions().await?;
            assert!(ensure_enableable(&overview, EXT_ID, true).is_ok());
            assert!(!offered(&engine).await?, "approved is not yet enabled");
            engine.set_enabled(EXT_ID, true).await?;
            assert!(offered(&engine).await?);
            Ok(())
        }
        .await;
        (engine, scratch, outcome)
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn update_arrives_disabled_and_needs_approval_again() -> Test {
    let releases = Arc::new(FakeReleases::default());
    releases.publish("v1.0.0", pack_zip("1.0.0")?)?;
    let source_handle = releases.clone();
    with_engine(releases, |engine, scratch| async move {
        let outcome = async {
            let installed = install(&engine, &source("")).await?;
            let key = installed.publisher_key.clone().ok_or("no publisher key")?;
            engine.trust_publisher(&key, "Test publisher").await?;
            engine.approve(EXT_ID, "1.0.0").await?;
            engine.set_enabled(EXT_ID, true).await?;

            let none = engine
                .check_extension_updates(UpdateOptions::default())
                .await?;
            assert!(none.iter().all(|u| !u.available));

            source_handle.publish("v1.1.0", pack_zip("1.1.0")?)?;
            let checks = engine
                .check_extension_updates(UpdateOptions::default())
                .await?;
            let check = checks
                .iter()
                .find(|u| u.extension_id == EXT_ID)
                .ok_or("no check")?;
            assert!(check.available);
            assert_eq!(check.latest_tag.as_deref(), Some("v1.1.0"));

            let updated = engine
                .update_extension(EXT_ID, UpdateOptions::default())
                .await?
                .ok_or("no update installed")?;
            assert_eq!(updated.version, "1.1.0");
            let now = current(&engine).await?;
            assert!(!now.enabled);
            assert_ne!(now.approval, ApprovalState::Approved);
            assert!(enable_refused(&engine).await?);

            engine.approve(EXT_ID, "1.1.0").await?;
            let overview = engine.extensions().await?;
            assert!(ensure_enableable(&overview, EXT_ID, true).is_ok());
            Ok(())
        }
        .await;
        (engine, scratch, outcome)
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn file_install_is_disabled_unapproved_and_tamper_proof() -> Test {
    let bytes = pack_zip("1.0.0")?;
    let mut tampered = bytes.clone();
    let needle = b"echo 1.0.0";
    let at = tampered
        .windows(needle.len())
        .position(|w| w == needle)
        .unwrap_or(tampered.len() / 2);
    tampered[at] ^= 1;

    let releases = Arc::new(FakeReleases::default());
    with_engine(releases, |engine, scratch| async move {
        let outcome = async {
            let bad = write_zip(&scratch.0, "tampered.zip", &tampered)?;
            assert!(engine.install_extension_file(&bad).await.is_err());
            assert!(engine.extensions().await?.extensions.is_empty());

            let text = write_zip(&scratch.0, "notes.txt", b"x")?;
            let refused = check_zip_path(&text.to_string_lossy()).err();
            assert_eq!(refused.map(|e| e.code), Some("extension.badArchive"));

            let good = write_zip(&scratch.0, "lapis-extension.zip", &bytes)?;
            let path = check_zip_path(&good.to_string_lossy())?;
            engine.install_extension_file(&path).await?;
            let now = current(&engine).await?;
            assert!(!now.enabled);
            assert_ne!(now.approval, ApprovalState::Approved);
            assert_eq!(now.source_key, "folder");
            assert!(enable_refused(&engine).await?);
            Ok(())
        }
        .await;
        (engine, scratch, outcome)
    })
    .await
}

#[test]
fn fingerprint_matches_the_publisher_tool() -> Test {
    let (public_key, expected) = test_key()?;
    assert_eq!(fingerprint(public_key).as_ref(), Some(expected));
    assert_eq!(
        lapis_extpack::key::fingerprint(public_key)?,
        fingerprint(public_key).ok_or("no fingerprint")?
    );
    assert_eq!(fingerprint("not a key"), None);
    assert_eq!(fingerprint(""), None);
    Ok(())
}
