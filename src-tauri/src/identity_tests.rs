use std::error::Error;

use super::*;

fn sample() -> Identity {
    Identity {
        account_name: "Ada".to_owned(),
        steam_id64: steam_id_from_account(5).to_string(),
        language: "german".to_owned(),
        generated: false,
    }
}

#[test]
fn account_numbers_map_to_ids_and_back() {
    assert_eq!(steam_id_from_account(1), 76_561_197_960_265_729);
    assert_eq!(account_of(76_561_197_960_265_729), Some(1));
    assert_eq!(account_of(STEAM_ID_BASE), None);
    assert_eq!(account_of(5), None);
    assert_eq!(account_of(STEAM_ID_BASE + (1 << 32)), None);
}

#[test]
fn a_new_account_is_never_zero_or_over_31_bits() {
    for seed in [[0u8; 16], [255u8; 16], [1u8; 16]] {
        let account = new_account(seed);
        assert!((1..=0x7fff_ffff).contains(&account), "{account}");
    }
}

#[test]
fn validation_trims_and_refuses_unsafe_text() {
    let mut padded = sample();
    padded.account_name = "  Ada  ".to_owned();
    assert_eq!(
        validate(&padded).map(|i| i.account_name).ok().as_deref(),
        Some("Ada")
    );
    for bad in ["", "[x", "a=b", "a\nb", &"x".repeat(33), "#c"] {
        let mut identity = sample();
        identity.account_name = bad.to_owned();
        assert_eq!(
            validate(&identity).err().map(|e| e.code),
            Some("identity.invalid"),
            "{bad:?}"
        );
    }
    for bad in ["", "12", "abc", "76561197960265728"] {
        let mut identity = sample();
        identity.steam_id64 = bad.to_owned();
        assert!(validate(&identity).is_err(), "{bad:?}");
    }
    let mut identity = sample();
    identity.language = "klingon".to_owned();
    assert!(validate(&identity).is_err());
}

#[test]
fn the_store_identity_carries_both_ids() {
    let store = to_store_identity(&sample());
    assert_eq!(store.platform, "steam");
    assert_eq!(store.user_id, steam_id_from_account(5).to_string());
    assert_eq!(store.account_id.as_deref(), Some("5"));
}

#[test]
fn a_chosen_name_is_stored_and_a_default_stays_nameless() {
    let chosen = to_store_identity(&sample());
    assert_eq!(chosen.display_name.as_deref(), Some("Ada"));
    let back = from_store_identity(&chosen, "german");
    assert_eq!(back, Some(sample()));

    let made = fresh();
    assert!(made.generated && made.account_name == "Player");
    let stored = to_store_identity(&made);
    assert_eq!(stored.display_name, None);
    let read = from_store_identity(&stored, "english");
    assert_eq!(read.as_ref().map(|i| i.generated), Some(true));
    assert_eq!(read.map(|i| i.steam_id64), Some(made.steam_id64));
}

#[test]
fn a_store_identity_that_is_not_a_personal_steam_id_is_not_read() {
    for bad in ["", "abc", "12", "76561197960265728"] {
        let store = StoreIdentity {
            platform: "steam".to_owned(),
            user_id: bad.to_owned(),
            ..Default::default()
        };
        assert_eq!(from_store_identity(&store, "english"), None, "{bad:?}");
    }
}

#[test]
fn the_default_has_a_valid_account() -> Result<(), Box<dyn Error>> {
    let made = fresh();
    assert!(account_of(made.steam_id64.parse()?).is_some());
    assert!(validate(&made).is_ok());
    Ok(())
}
