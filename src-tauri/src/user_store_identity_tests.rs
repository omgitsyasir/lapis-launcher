use lapis_engine::StoreIdentity;

use super::{checked, merge, StoreIdentityInput};

fn input(user_id: &str, account_id: Option<&str>) -> StoreIdentityInput {
    StoreIdentityInput {
        platform: "steam".to_owned(),
        user_id: user_id.to_owned(),
        account_id: account_id.map(str::to_owned),
    }
}

#[test]
fn merge_keeps_the_other_fields_and_replaces_the_ids() {
    let current = StoreIdentity {
        platform: "steam".to_owned(),
        user_id: "old".to_owned(),
        account_id: Some("1".to_owned()),
        display_name: Some("Ada".to_owned()),
    };
    let merged = merge(Some(current.clone()), input("new", Some("2")));
    assert_eq!(
        merged,
        StoreIdentity {
            user_id: "new".to_owned(),
            account_id: Some("2".to_owned()),
            ..current.clone()
        }
    );
    // The old account number does not stay with a new user id.
    assert_eq!(merge(Some(current), input("new", None)).account_id, None);
}

#[test]
fn merge_without_a_current_identity_builds_one() {
    let built = merge(None, input("new", Some("2")));
    assert_eq!(
        built,
        StoreIdentity {
            platform: "steam".to_owned(),
            user_id: "new".to_owned(),
            account_id: Some("2".to_owned()),
            display_name: None,
        }
    );
}

#[test]
fn a_steam_user_id_must_be_a_steam_id64_and_fills_the_account_id() {
    let account_of = |input| checked(input).map(|out| out.account_id);
    let filled = account_of(input("76561197960265770", None));
    assert!(matches!(filled, Ok(Some(ref account)) if account == "42"));
    // A given account id is kept.
    let kept = account_of(input("76561197960265770", Some("7")));
    assert!(matches!(kept, Ok(Some(ref account)) if account == "7"));
    // Not digits, account 0, below the base, past 32 bits, a sign.
    for bad in [
        "new",
        "",
        "76561197960265728",
        "42",
        "76561202255233024",
        "+76561197960265770",
    ] {
        let refused = checked(input(bad, Some("42")));
        assert!(matches!(refused, Err(ref e) if e.code == "identity.invalid"));
    }
    let other = StoreIdentityInput {
        platform: "epic".to_owned(),
        ..input("abc", None)
    };
    assert!(matches!(checked(other), Ok(ref out) if out.account_id.is_none()));
}
