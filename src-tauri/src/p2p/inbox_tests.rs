use std::error::Error;

use super::*;
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn Error>>;

const GAME_FILE: &str = "lapis-offer-t-0123456789abcdef0123456789abcdef01234567.json";

fn paired() -> Vec<String> {
    vec!["AAAA-BBBB".to_owned()]
}

#[test]
fn own_device_sync_traffic_needs_the_prefix_and_the_full_role() {
    let name = "lapis-sync-DEV1-42.json";
    assert!(is_own_sync_traffic(name, Some("full")));
    assert!(is_own_sync_traffic("lapis-sync-", Some("full")));
    assert!(is_own_sync_traffic(name, Some("admin")));
    assert!(!is_own_sync_traffic(name, Some("Admin")));
    assert!(!is_own_sync_traffic(name, Some("restricted")));
    assert!(!is_own_sync_traffic(name, Some("other")));
    assert!(!is_own_sync_traffic(name, None));
    assert!(!is_own_sync_traffic(GAME_FILE, Some("full")));
    for odd in ["xlapis-sync-1.json", "Lapis-Sync-1.json", ""] {
        assert!(!is_own_sync_traffic(odd, Some("full")), "{odd}");
    }
}

#[test]
fn a_good_offer_from_a_friend_is_left_for_the_user() {
    assert!(!should_auto_reject(
        &paired(),
        "AAAA-BBBB",
        GAME_FILE,
        1,
        4_000
    ));
    assert!(!should_auto_reject(
        &paired(),
        "AAAA-BBBB",
        "lapis-offer-x-my-ext-1-0.json",
        1,
        65_536
    ));
}

#[test]
fn strangers_bad_names_extra_files_and_big_offers_are_rejected() {
    assert!(should_auto_reject(&paired(), "ZZZZ", GAME_FILE, 1, 10));
    for name in [
        "../lapis-offer-t-0123456789abcdef0123456789abcdef01234567.json",
        "lapis-offer-t-xyz.json",
        "lapis-offer-t-0123456789abcdef0123456789abcdef01234567.exe",
        "lapis-offer-x-.json",
        "lapis-offer-x-UPPER.json",
        "movie.mkv",
    ] {
        assert!(
            should_auto_reject(&paired(), "AAAA-BBBB", name, 1, 10),
            "{name}"
        );
    }
    assert!(should_auto_reject(&paired(), "AAAA-BBBB", GAME_FILE, 2, 10));
    assert!(should_auto_reject(&paired(), "AAAA-BBBB", GAME_FILE, 0, 10));
    assert!(should_auto_reject(
        &paired(),
        "AAAA-BBBB",
        GAME_FILE,
        1,
        65_537
    ));
    assert!(should_auto_reject(&paired(), "AAAA-BBBB", GAME_FILE, 1, -1));
}

#[test]
fn ids_used_in_folder_names_are_checked() {
    assert!(valid_id("AB12-cd"));
    for bad in ["", "a/b", "..", "a b", "a\\b", &"x".repeat(129)] {
        assert!(!valid_id(bad), "{bad}");
    }
}

#[test]
fn kinds_follow_the_share_prefix() {
    assert_eq!(kind_of(GAME_FILE), Some(OfferKind::Game));
    assert_eq!(
        kind_of("lapis-offer-x-a-1.json"),
        Some(OfferKind::Extension)
    );
    assert_eq!(kind_of("other.json"), None);
}

fn folder_with(files: &[(&str, &[u8])]) -> Result<Scratch, Box<dyn Error>> {
    let scratch = Scratch::new()?;
    for (name, bytes) in files {
        std::fs::write(scratch.0.join(name), bytes)?;
    }
    Ok(scratch)
}

#[test]
fn a_card_folder_holds_exactly_one_card_file() -> Test {
    let one = folder_with(&[(GAME_FILE, b"{}")])?;
    assert_eq!(
        read_card_folder(&one.0)?,
        (GAME_FILE.to_owned(), b"{}".to_vec())
    );
    let two = folder_with(&[(GAME_FILE, b"{}"), ("extra.txt", b"x")])?;
    assert!(read_card_folder(&two.0).is_err());
    let wrong = folder_with(&[("notes.json", b"{}")])?;
    assert!(read_card_folder(&wrong.0).is_err());
    let none = folder_with(&[])?;
    assert!(read_card_folder(&none.0).is_err());
    let big = folder_with(&[(GAME_FILE, &vec![b'x'; 65_537])])?;
    assert!(read_card_folder(&big.0).is_err());
    let nested = Scratch::new()?;
    std::fs::create_dir(nested.0.join(GAME_FILE))?;
    assert!(read_card_folder(&nested.0).is_err());
    Ok(())
}

#[test]
fn a_bad_card_folder_says_the_offer_is_invalid() -> Test {
    let none = folder_with(&[])?;
    let failed = read_card_folder(&none.0).err().ok_or("expected an error")?;
    assert_eq!(
        (failed.code, failed.message.as_str()),
        ("p2p.bad-offer", "offer is invalid")
    );
    Ok(())
}

#[test]
fn the_extension_folder_holds_exactly_this_platforms_zip() -> Test {
    let ok = folder_with(&[("lapis-extension-windows.zip", b"PK")])?;
    assert!(single_zip(&ok.0, "windows").is_ok());
    assert!(single_zip(&ok.0, "linux").is_err());
    let two = folder_with(&[("lapis-extension-windows.zip", b"PK"), ("b.zip", b"PK")])?;
    assert!(single_zip(&two.0, "windows").is_err());
    let wrong = folder_with(&[("evil.zip", b"PK")])?;
    assert!(single_zip(&wrong.0, "windows").is_err());
    let folder = Scratch::new()?;
    std::fs::create_dir(folder.0.join("lapis-extension-windows.zip"))?;
    assert!(single_zip(&folder.0, "windows").is_err());
    Ok(())
}

#[test]
fn a_link_is_not_a_regular_file() -> Test {
    let dir = Scratch::new()?;
    let target = dir.0.join("real.zip");
    std::fs::write(&target, b"PK")?;
    let link_dir = Scratch::new()?;
    let link = link_dir.0.join("lapis-extension-windows.zip");
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&target, &link);
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&target, &link);
    if made.is_err() {
        eprintln!("skipped: this OS refuses to create a symlink here");
        return Ok(());
    }
    assert!(single_zip(&link_dir.0, "windows").is_err());
    Ok(())
}
