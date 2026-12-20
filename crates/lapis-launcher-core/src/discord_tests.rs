use std::path::PathBuf;

use lapis_engine::EngineError;
use serde_json::json;
use tokio::time::Instant;

use super::{
    VISIBILITY_DEBOUNCE, VisibilityTracker, decide_visible, is_pipe_metadata_detected,
    parse_status, status_from, unix_ipc_candidates,
};

fn failure(code: &'static str) -> EngineError {
    EngineError {
        code,
        message: "x".to_owned(),
        notices: Vec::new(),
        data: None,
    }
}

#[test]
fn pipe_metadata_treats_ok_and_pipe_busy_as_detected() {
    assert!(is_pipe_metadata_detected(&Ok(())));
    let busy = Err(std::io::Error::from_raw_os_error(231));
    assert!(is_pipe_metadata_detected(&busy));
    let not_found = Err(std::io::Error::from_raw_os_error(2));
    assert!(!is_pipe_metadata_detected(&not_found));
}

#[test]
fn unix_ipc_candidates_cover_native_flatpak_snap_and_vesktop() {
    let dirs = vec![PathBuf::from("/run/user/1000")];
    let candidates = unix_ipc_candidates(&dirs);
    assert_eq!(candidates.len(), 40);
    assert!(candidates.contains(&PathBuf::from("/run/user/1000/discord-ipc-0")));
    assert!(candidates.contains(&PathBuf::from(
        "/run/user/1000/app/com.discordapp.Discord/discord-ipc-9"
    )));
    assert!(candidates.contains(&PathBuf::from("/run/user/1000/snap.discord/discord-ipc-3")));
    assert!(candidates.contains(&PathBuf::from(
        "/run/user/1000/.flatpak/dev.vencord.Vesktop/xdg-run/discord-ipc-1"
    )));
}

#[test]
fn connected_answer_and_problem_are_mapped_with_detection_and_config_flags() {
    let connected = parse_status(
        &json!({"discord": "connected", "showing": true}),
        true,
        true,
    );
    assert_eq!(connected.discord, "connected");
    assert!(connected.showing);
    assert_eq!(connected.extension, "running");
    assert!(connected.detected);
    assert!(connected.application_id_configured);
    assert!(connected.problem.is_none());

    let problem_status = parse_status(
        &json!({
            "discord": "disconnected",
            "showing": false,
            "problem": {"code": "discord.application-id-missing", "message": "No id"},
        }),
        false,
        false,
    );
    assert!(!problem_status.detected);
    assert!(!problem_status.application_id_configured);
    assert_eq!(
        problem_status.problem.as_ref().map(|p| p.code.as_str()),
        Some("discord.application-id-missing")
    );
    assert_eq!(
        problem_status.problem.as_ref().map(|p| p.message.as_str()),
        Some("No id")
    );

    let odd = parse_status(&json!({"discord": 3, "showing": "yes"}), true, false);
    assert_eq!((odd.discord.as_str(), odd.showing), ("disconnected", false));
}

#[test]
fn missing_or_stopped_extension_becomes_a_status_state() {
    let missing = status_from(Err(failure("extension.notFound")), true, true);
    assert_eq!(
        missing.as_ref().map(|s| s.extension.as_str()).ok(),
        Some("notInstalled")
    );
    assert_eq!(
        missing
            .as_ref()
            .map(|s| (s.detected, s.application_id_configured))
            .ok(),
        Some((true, true))
    );

    for code in [
        "extension.disabled",
        "extension.notUsable",
        "extension.notRunning",
        "extension.callTimeout",
    ] {
        let stopped = status_from(Err(failure(code)), false, true);
        assert_eq!(
            stopped.as_ref().map(|s| s.extension.as_str()).ok(),
            Some("notRunning")
        );
        assert_eq!(stopped.map(|s| s.showing).ok(), Some(false));
    }

    let other = status_from(Err(failure("extension.callFailed")), true, false);
    assert_eq!(other.err().map(|e| e.code), Some("extension.callFailed"));
}

#[test]
fn visibility_tracker_debounces_and_ignores_flicker() {
    assert!(decide_visible(true, false));
    assert!(!decide_visible(true, true));
    assert!(!decide_visible(false, false));
    assert!(!decide_visible(false, true));

    let start = Instant::now();
    let mut tracker = VisibilityTracker::new(true);
    assert_eq!(tracker.observe(true, start), None);
    assert_eq!(tracker.observe(false, start), None);
    assert_eq!(tracker.observe(true, start + VISIBILITY_DEBOUNCE / 2), None);
    assert_eq!(
        tracker.observe(false, start + VISIBILITY_DEBOUNCE * 2),
        None
    );
    assert_eq!(
        tracker.observe(false, start + VISIBILITY_DEBOUNCE * 3),
        Some(false)
    );
    assert_eq!(
        tracker.observe(false, start + VISIBILITY_DEBOUNCE * 4),
        None
    );
    assert_eq!(tracker.observe(true, start + VISIBILITY_DEBOUNCE * 4), None);
    assert_eq!(
        tracker.observe(true, start + VISIBILITY_DEBOUNCE * 5),
        Some(true)
    );
}
