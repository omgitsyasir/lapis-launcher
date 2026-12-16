use lapis_engine::EngineError;
use serde_json::json;

use super::{parse_status, status_from};

fn failure(code: &'static str) -> EngineError {
    EngineError {
        code,
        message: "x".to_owned(),
        notices: Vec::new(),
        data: None,
    }
}

#[test]
fn a_connected_answer_is_passed_on() {
    let status = parse_status(&json!({"discord": "connected", "showing": true}));
    assert_eq!(
        (status.discord, status.showing, status.extension),
        ("connected", true, "running")
    );
    assert!(status.problem.is_none());
}

#[test]
fn a_problem_keeps_its_code_and_message() {
    let status = parse_status(&json!({
        "discord": "disconnected",
        "showing": false,
        "problem": {"code": "discord.application-id-missing", "message": "No id"},
    }));
    let problem = status.problem;
    assert_eq!(
        problem.as_ref().map(|p| p.code.as_str()),
        Some("discord.application-id-missing")
    );
    assert_eq!(problem.as_ref().map(|p| p.message.as_str()), Some("No id"));
}

#[test]
fn an_odd_answer_reads_as_disconnected() {
    let status = parse_status(&json!({"discord": 3, "showing": "yes"}));
    assert_eq!((status.discord, status.showing), ("disconnected", false));
}

#[test]
fn a_missing_or_stopped_extension_is_a_state() {
    let missing = status_from(Err(failure("extension.notFound"))).map(|s| s.extension);
    assert_eq!(missing.ok(), Some("notInstalled"));
    for code in [
        "extension.disabled",
        "extension.notRunning",
        "extension.callTimeout",
    ] {
        let stopped = status_from(Err(failure(code)));
        assert_eq!(
            stopped.as_ref().map(|s| s.extension).ok(),
            Some("notRunning")
        );
        assert_eq!(stopped.map(|s| s.showing).ok(), Some(false));
    }
}

#[test]
fn another_failure_stays_an_error() {
    let other = status_from(Err(failure("extension.callFailed")));
    assert_eq!(other.err().map(|e| e.code), Some("extension.callFailed"));
}
