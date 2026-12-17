use serde_json::json;

use super::*;
use crate::p2p::checks::daemon_entry;
use crate::p2p::Scratch;

/// A package whose manifest lists one daemon but whose file on disk is different.
fn tampered() -> Result<(Scratch, Target), Box<dyn std::error::Error>> {
    let scratch = Scratch::new()?;
    let folder = scratch.0.join("ext");
    std::fs::create_dir_all(folder.join("bin"))?;
    std::fs::write(folder.join(daemon_entry()), b"not the listed daemon")?;
    let listed = b"the listed daemon";
    let manifest = json!({
        "entryPoints": ["bin/lapis-p2p-acquire", daemon_entry()],
        "files": [{"path": daemon_entry(), "size": listed.len(), "blake3": lapis_fs::hash_bytes(listed)}],
    });
    std::fs::write(folder.join("lapis-extension.json"), manifest.to_string())?;
    let target = Target {
        folder,
        version: "0.1.0".to_owned(),
    };
    Ok((scratch, target))
}

#[tokio::test]
async fn a_tampered_daemon_file_is_never_run_by_any_path() -> Result<(), Box<dyn std::error::Error>>
{
    let (scratch, target) = tampered()?;
    let spawner = ProdSpawner::new(Paths::new(scratch.0.join("data")), Default::default());
    // A run would fail differently (it is not an executable); a hash check names the manifest.
    let mismatch = |e: &str| e.contains("does not match its manifest");
    let prepared = spawner.prepare(&target).await;
    assert!(
        matches!(&prepared, Err(StartError::Incompatible(m)) if mismatch(m)),
        "{prepared:?}"
    );
    let started = spawner.start(&target).await.err();
    assert!(
        matches!(&started, Some(StartError::Incompatible(m)) if mismatch(m)),
        "{started:?}"
    );
    let orphan = spawner.orphan_address(&target).await;
    assert!(orphan.as_ref().is_err_and(|m| mismatch(m)), "{orphan:?}");
    assert!(!scratch.0.join("data").exists(), "nothing was started");
    Ok(())
}
