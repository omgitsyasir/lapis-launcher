use std::error::Error;
use std::path::Path;

use lapis_engine::{CanonicalId, ExtensionKind, GameEntity, GameState, InstalledExtension};
use lapis_extpack::args::PackRequest;
use lapis_extpack::{key, pack, Platform};
use lapis_p2p::card::{parse_card, Card};
use lapis_p2p::share::{extension_share, game_share};
use serde_json::{json, Value};

use super::checks::platform;
use super::offer_extension::{build_package, check_record, extension_card};
use super::offer_game::{game_card, prepare};
use super::receive::game_request;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

/// An installed game over a real folder, with the hash the engine would have recorded.
fn installed(dir: &Path) -> Result<GameEntity, Box<dyn Error>> {
    std::fs::create_dir_all(dir.join("data"))?;
    std::fs::write(dir.join("game.exe"), b"exe")?;
    std::fs::write(dir.join("data").join("a.bin"), b"payload")?;
    let mut game = GameEntity::new(CanonicalId::parse("local:demo")?, "Demo");
    game.state = GameState::Installed;
    game.install_dir = Some(dir.to_path_buf());
    game.tree_hash = Some(lapis_fs::hash_tree(dir)?.root.to_string());
    game.capabilities.can_share_p2p = true;
    game.actions = vec![lapis_engine::LaunchAction::primary("Play", "game.exe")];
    Ok(game)
}

fn code(result: Result<impl std::fmt::Debug, lapis_engine::EngineError>) -> &'static str {
    result.err().map_or("ok", |e| e.code)
}

#[test]
fn a_game_card_is_accepted_by_the_receivers_parser() -> Test {
    let scratch = Scratch::new()?;
    let game = installed(&scratch.0.join("g"))?;
    let prepared = prepare(&game)?;
    assert_eq!((prepared.file_count, prepared.size_bytes), (2, 10));
    let offer = game_card(&game, &prepared, 1_800_000_000)?;
    let tree = game.tree_hash.clone().ok_or("no hash")?;
    assert_eq!(Some(offer.share.as_str()), game_share(&tree).as_deref());
    match parse_card(&offer.bytes, &offer.file_name, platform())? {
        Card::Game(card) => {
            assert_eq!(
                (card.title.as_str(), card.canonical_id.as_str()),
                ("Demo", "local:demo")
            );
            assert_eq!(card.actions.len(), 1);
            assert_eq!(card.actions[0].executable, "game.exe");
        }
        Card::Extension(_) => return Err("expected a game card".into()),
    }
    Ok(())
}

#[test]
fn the_sender_preconditions_each_refuse_with_their_code() -> Test {
    let scratch = Scratch::new()?;
    let dir = scratch.0.join("g");
    let game = installed(&dir)?;
    assert_eq!(code(prepare(&game)), "ok");

    let mut running = game.clone();
    running.state = GameState::Running;
    assert_eq!(code(prepare(&running)), "p2p.game-running");
    let mut not_shareable = game.clone();
    not_shareable.capabilities.can_share_p2p = false;
    assert_eq!(code(prepare(&not_shareable)), "p2p.not-shareable");
    let mut not_installed = game.clone();
    not_installed.state = GameState::Catalog;
    assert_eq!(code(prepare(&not_installed)), "p2p.not-shareable");
    let mut unhashed = game.clone();
    unhashed.tree_hash = None;
    assert_eq!(code(prepare(&unhashed)), "p2p.not-shareable");

    std::fs::create_dir(dir.join(".lapis-vanilla"))?;
    std::fs::write(dir.join(".lapis-vanilla").join("overlay-emu.json"), "{}")?;
    assert_eq!(code(prepare(&game)), "p2p.overlay-present");
    std::fs::remove_dir_all(dir.join(".lapis-vanilla"))?;

    std::fs::write(dir.join("data").join("a.bin"), b"changed")?;
    assert_eq!(code(prepare(&game)), "p2p.files-changed");
    Ok(())
}

#[test]
fn an_action_outside_the_game_folder_is_refused() -> Test {
    let scratch = Scratch::new()?;
    let mut game = installed(&scratch.0.join("g"))?;
    let prepared = prepare(&game)?;
    for bad in [
        "C:/Windows/notepad.exe",
        "../evil.exe",
        "/bin/sh",
        "a//b.exe",
    ] {
        game.actions = vec![lapis_engine::LaunchAction::primary("Play", bad)];
        assert_eq!(
            code(game_card(&game, &prepared, 1)),
            "p2p.not-shareable",
            "{bad}"
        );
    }
    game.actions = vec![lapis_engine::LaunchAction::primary("Play", "bin\\game.exe")];
    let offer = game_card(&game, &prepared, 1)?;
    assert!(String::from_utf8_lossy(&offer.bytes).contains("bin/game.exe"));
    Ok(())
}

#[test]
fn a_card_over_64_kib_is_refused() -> Test {
    let scratch = Scratch::new()?;
    let mut game = installed(&scratch.0.join("g"))?;
    let prepared = prepare(&game)?;
    let mut action = lapis_engine::LaunchAction::primary("Play", "game.exe");
    action.arguments = vec!["x".repeat(500); 16];
    game.actions = vec![action; 16];
    assert_eq!(code(game_card(&game, &prepared, 1)), "p2p.not-shareable");
    Ok(())
}

#[test]
fn the_driver_state_for_a_received_card_is_accepted_by_the_sidecars_parser() -> Test {
    let scratch = Scratch::new()?;
    let game = installed(&scratch.0.join("g"))?;
    let offer = game_card(&game, &prepare(&game)?, 1)?;
    let Card::Game(card) = parse_card(&offer.bytes, &offer.file_name, platform())? else {
        return Err("expected a game card".into());
    };
    let request = game_request(&card, "AAAA-BBBB", "Ann", &scratch.0.join("lib"))?;
    assert_eq!(request.driver_key, "p2p");
    assert_eq!(request.source.driver_key, "p2p");
    assert_eq!(request.source.scope, "AAAA-BBBB");
    assert_eq!(request.source.external_key, card.share);
    assert_eq!(
        request.source.manifest_hash.as_deref(),
        Some(card.tree_hash.as_str())
    );
    assert_eq!(
        request.expected_tree_hash.map(|t| t.to_string()),
        Some(card.tree_hash.clone())
    );
    let state =
        lapis_p2p::state::parse(request.driver_state.as_deref()).map_err(|e| format!("{e:?}"))?;
    assert_eq!(
        (state.peer.as_str(), state.share.as_str()),
        ("AAAA-BBBB", card.share.as_str())
    );
    assert_eq!(state.content.actions.len(), 1);
    assert!(game_request(&card, "../x", "Ann", &scratch.0).is_err());
    Ok(())
}

/// A signed package for `platform()`, unpacked as an installed folder.
fn installed_extension(root: &Path) -> Result<InstalledExtension, Box<dyn Error>> {
    let seed_dir = root.join("seed");
    std::fs::create_dir_all(&seed_dir)?;
    let generated = key::generate(&seed_dir.join("seed"))?;
    std::env::set_var(
        key::SEED_VARIABLE,
        std::fs::read_to_string(seed_dir.join("seed"))?.trim(),
    );
    let staging = root.join("staging");
    std::fs::create_dir_all(staging.join("bin"))?;
    std::fs::write(staging.join("bin").join("tool"), b"#!/bin/sh\n")?;
    std::fs::write(staging.join("notes.txt"), b"data")?;
    let template = json!({
        "schemaVersion": 1, "id": "test.shared.ext", "version": "0.0.1", "kind": "Acquisition",
        "displayName": "Shared", "entryPoints": ["bin/tool"], "platforms": [platform()],
        "provides": ["acquisition:test"],
    });
    std::fs::write(root.join("template.json"), template.to_string())?;
    let platform = Platform::parse(platform())?;
    let packed = pack::pack(&PackRequest {
        manifest: root.join("template.json"),
        platform,
        root: staging,
        out: root.join("out"),
        version: Some("1.2.3".to_owned()),
    })?;
    let folder = root.join("installed");
    zip::ZipArchive::new(std::fs::File::open(packed.zip)?)?.extract(&folder)?;
    Ok(InstalledExtension {
        id: "test.shared.ext".to_owned(),
        version: "1.2.3".to_owned(),
        kind: ExtensionKind::Acquisition,
        display_name: "Shared".to_owned(),
        enabled: false,
        is_executable: true,
        folder: folder.to_string_lossy().into_owned(),
        source_key: "folder".to_owned(),
        publisher_key: Some(generated.public_key),
        installed_at: Default::default(),
        provides: vec!["acquisition:test".to_owned()],
        permissions: Vec::new(),
        approval: lapis_engine::ApprovalState::Approved,
        problem: None,
    })
}

#[test]
fn a_rebuilt_extension_package_passes_the_engines_archive_check_and_its_card_parses() -> Test {
    let scratch = Scratch::new()?;
    let record = installed_extension(&scratch.0)?;
    let ext = scratch.0.join("outbox").join("ext");
    let package = build_package(&record, &ext, &scratch.0.join("tmp"))?;
    assert_eq!(
        package.zip.file_name().and_then(|n| n.to_str()),
        Some(format!("lapis-extension-{}.zip", platform()).as_str())
    );
    let (size, blake3) = lapis_fs::hash_file(&package.zip)?;
    assert_eq!(
        (package.size, package.blake3.as_str()),
        (size, blake3.as_str())
    );
    assert_eq!(
        package.share,
        extension_share("test.shared.ext", "1.2.3", &blake3)
    );
    let offer = extension_card(&record, &package, 1)?;
    let Card::Extension(card) = parse_card(&offer.bytes, &offer.file_name, platform())? else {
        return Err("expected an extension card".into());
    };
    assert_eq!(
        (
            card.id.as_str(),
            card.version.as_str(),
            card.blake3.as_str()
        ),
        ("test.shared.ext", "1.2.3", blake3.as_str())
    );
    let raw: Value = serde_json::from_slice(&offer.bytes)?;
    assert_eq!(raw["publisherKey"], json!(record.publisher_key));
    // The same package builds to the same bytes, so a second offer changes nothing.
    let again = build_package(&record, &ext, &scratch.0.join("tmp"))?;
    assert_eq!((again.blake3, again.share), (package.blake3, package.share));
    Ok(())
}

#[test]
fn only_sound_extensions_may_be_sent() -> Test {
    let scratch = Scratch::new()?;
    let mut record = installed_extension(&scratch.0)?;
    assert!(check_record(&record).is_ok());
    for approval in [
        lapis_engine::ApprovalState::Needed,
        lapis_engine::ApprovalState::Changed,
        lapis_engine::ApprovalState::Refused,
    ] {
        record.approval = approval;
        assert_eq!(code(check_record(&record)), "p2p.not-shareable");
    }
    record.approval = lapis_engine::ApprovalState::NotRequired;
    record.problem = Some("broken".to_owned());
    assert_eq!(code(check_record(&record)), "p2p.not-shareable");
    Ok(())
}

#[test]
fn a_pulled_package_must_match_the_cards_size_and_hash() -> Test {
    use super::receive::verify_zip;
    let scratch = Scratch::new()?;
    let record = installed_extension(&scratch.0)?;
    let package = build_package(&record, &scratch.0.join("ext"), &scratch.0.join("tmp"))?;
    let offer = extension_card(&record, &package, 1)?;
    let Card::Extension(card) = parse_card(&offer.bytes, &offer.file_name, platform())? else {
        return Err("expected an extension card".into());
    };
    verify_zip(&package.zip, &card)?;
    let mut bytes = std::fs::read(&package.zip)?;
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&package.zip, &bytes)?;
    assert_eq!(
        verify_zip(&package.zip, &card).err().map(|e| e.code),
        Some("p2p.bad-offer")
    );
    Ok(())
}
