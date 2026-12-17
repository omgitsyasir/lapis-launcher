use lapis_engine::StoreIdentity;

use super::{merge, StoreIdentityInput};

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
