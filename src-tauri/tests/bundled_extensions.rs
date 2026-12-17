//! The pinned official extensions, as fetched by `just fetch-extensions`, installed into a
//! real engine: each must land in the registry slot and with the overlay fields the launcher
//! relies on. Catches a manifest regression from any repo at pin time. Without the fetched
//! zips the test skips locally and fails in CI (`CI` set), where the workflow fetches them.

mod support;

use std::path::{Path, PathBuf};

use lapis_domain::{ExtensionKind, Permission};
use lapis_engine::{CapabilityDto, OverlayRole, RegistryDto};
use lapis_launcher_lib::emulator_binding::candidates;
use support::bed::Bed;
use support::Test;

/// What an overlay pack must declare for the launcher to bind it.
struct Overlay {
    role: OverlayRole,
    emulates: Option<&'static str>,
    prepare: bool,
}

/// Every pin must be listed here: a new pin without an expectation fails the test.
fn expected(id: &str) -> Option<(&'static str, Option<Overlay>)> {
    Some(match id {
        "lapis-meta-steam" => ("metadata", None),
        "lapis-p2p" => ("acquisition", None),
        "lapis-p2p-sync" => ("remote", None),
        "lapis-remote-store" => ("remote", None),
        "lapis-hud" => ("companion", None),
        "lapis-discord" | "lapis-p2p-friends" => ("service", None),
        "lapis-emu-steam" => (
            "overlay",
            Some(Overlay {
                role: OverlayRole::Emulator,
                emulates: Some("steam"),
                prepare: true,
            }),
        ),
        _ => return None,
    })
}

fn slot<'a>(registry: &'a RegistryDto, name: &str) -> &'a [CapabilityDto] {
    match name {
        "metadata" => &registry.metadata,
        "acquisition" => &registry.acquisition,
        "companion" => &registry.companion,
        "overlay" => &registry.overlay,
        "remote" => &registry.remote,
        _ => &[],
    }
}

/// `(id, tag)` of every pin in `bundled-extensions.json`.
fn pins(root: &Path) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(root.join("bundled-extensions.json"))?;
    let json: serde_json::Value = serde_json::from_str(&text)?;
    let list = json["extensions"].as_array().ok_or("no extensions array")?;
    list.iter()
        .map(|pin| {
            let id = pin["id"].as_str().ok_or("pin without id")?;
            let tag = pin["tag"].as_str().ok_or("pin without tag")?;
            Ok((id.to_owned(), tag.to_owned()))
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn every_bundled_extension_installs_into_its_registry_slot() -> Test {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let zips = root.join("resources").join("extensions");
    let pins = pins(&root)?;
    let missing: Vec<_> = pins
        .iter()
        .filter(|(id, _)| !zips.join(format!("{id}.zip")).is_file())
        .map(|(id, _)| id.clone())
        .collect();
    if !missing.is_empty() {
        if std::env::var_os("CI").is_some() {
            return Err(format!("not fetched: {missing:?} (run just fetch-extensions)").into());
        }
        eprintln!("skipped: run `just fetch-extensions` first (missing {missing:?})");
        return Ok(());
    }
    let bed = Bed::new().await?;
    let outcome = async {
        for (id, tag) in &pins {
            let (kind, overlay) = expected(id).ok_or(format!("no expectation for pin {id}"))?;
            bed.engine
                .install_extension_file(&zips.join(format!("{id}.zip")))
                .await?;
            bed.engine.set_enabled(id, true).await?;
            let registry = bed.engine.registry().await?;
            if kind == "service" {
                // A service provides no capability key, so it is not in a registry slot: it is
                // an enabled, sound record of kind Service with the permissions it asks for.
                let all = bed.engine.extensions().await?;
                let record = all
                    .extensions
                    .iter()
                    .find(|e| e.id.eq_ignore_ascii_case(id))
                    .ok_or(format!("{id} is not installed"))?;
                assert_eq!(record.kind, ExtensionKind::Service, "{id}: kind");
                assert!(
                    record.enabled && record.problem.is_none(),
                    "{id}: not usable"
                );
                assert!(
                    tag.ends_with(&record.version),
                    "{id}: installed {} but pinned {tag}",
                    record.version
                );
                let wanted = match id.as_str() {
                    "lapis-p2p-friends" => Permission::Friends,
                    _ => Permission::Library,
                };
                assert!(
                    record.permissions.contains(&wanted),
                    "{id}: {wanted:?} permission"
                );
                continue;
            }
            let entry = slot(&registry, kind)
                .iter()
                .find(|e| e.extension_id.eq_ignore_ascii_case(id))
                .ok_or(format!("{id} is not listed as {kind}"))?;
            assert!(
                tag.ends_with(&entry.version),
                "{id}: installed {} but pinned {tag}",
                entry.version
            );
            match overlay {
                Some(want) => {
                    assert_eq!(entry.role, Some(want.role), "{id}: overlay role");
                    assert_eq!(entry.emulates.as_deref(), want.emulates, "{id}: emulates");
                    assert_eq!(entry.prepare, Some(want.prepare), "{id}: prepare");
                    // What the bind UI lists: the launcher's own candidate for the pack.
                    let listed = candidates(&bed.engine.extensions().await?, &registry);
                    let offered = listed.iter().find(|c| c.id.eq_ignore_ascii_case(id));
                    assert!(
                        offered.is_some_and(|c| c.usable && c.prepare),
                        "{id}: not offered for binding"
                    );
                }
                None => assert_eq!(entry.role, None, "{id}: not an overlay"),
            }
        }
        Ok(())
    }
    .await;
    bed.finish(outcome).await
}
