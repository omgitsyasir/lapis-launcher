use serde_json::json;

use super::{check_remote_method, with_remote_id, REMOTE_METHODS};

#[test]
fn the_five_remote_methods_pass() {
    for method in REMOTE_METHODS {
        assert!(check_remote_method(method).is_ok(), "{method}");
    }
}

#[test]
fn every_other_method_is_refused_before_the_engine() {
    for method in [
        "x.ping",
        "initialize",
        "shutdown",
        "configure",
        "$/cancel",
        "",
        "Status",
    ] {
        let refused = check_remote_method(method).err().map(|error| error.code);
        assert_eq!(refused, Some("extension.callNotAllowed"), "{method}");
    }
}

#[test]
fn the_remote_id_is_set_on_the_params() {
    let set = with_remote_id(json!({"passphrase": "p", "remoteId": "other"}), "r1").ok();
    assert_eq!(set, Some(json!({"passphrase": "p", "remoteId": "r1"})));
    assert_eq!(
        with_remote_id(json!(null), "r1").ok(),
        Some(json!({"remoteId": "r1"}))
    );
}

#[test]
fn params_that_are_not_an_object_are_refused() {
    let refused = with_remote_id(json!([1]), "r1")
        .err()
        .map(|error| error.code);
    assert_eq!(refused, Some("extension.callNotAllowed"));
}
