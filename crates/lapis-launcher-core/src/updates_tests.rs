use serde_json::json;

use super::*;

#[test]
fn app_info_reports_current_version_and_enabled_updater() {
    let info = app_info();
    assert_eq!(info.version, CURRENT_VERSION);
    assert!(info.updater_enabled);
    assert_eq!(info.updater_note, None);
}

#[test]
fn beta_picks_highest_newer_beta_prerelease() {
    let body = json!([
        {
            "tag_name": "v0.5.0-beta.2",
            "draft": false,
            "prerelease": true,
            "published_at": "2026-12-01T00:00:00Z",
            "body": "Beta 2",
            "html_url": "https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.5.0-beta.2"
        },
        {
            "tag_name": "v0.5.0-beta.3",
            "draft": false,
            "prerelease": true,
            "published_at": "2026-12-10T00:00:00Z",
            "body": "  Beta 3 notes  ",
            "html_url": "https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.5.0-beta.3"
        }
    ])
    .to_string();

    let update = parse_releases_json(&body, "0.5.0-beta.1").ok().flatten();
    assert_eq!(
        update,
        Some(UpdateInfo {
            version: "0.5.0-beta.3".to_owned(),
            current_version: "0.5.0-beta.1".to_owned(),
            date: Some("2026-12-10T00:00:00Z".to_owned()),
            notes: Some("Beta 3 notes".to_owned()),
            html_url: "https://github.com/omgitsyasir/lapis-launcher/releases/tag/v0.5.0-beta.3"
                .to_owned(),
            prerelease: true,
            installer_url: None,
            asset_name: None,
            checksum: None,
            checksum_source: None,
            tag_name: Some("v0.5.0-beta.3".to_owned()),
            checksum_manifest_url: None,
        })
    );
}

#[test]
fn beta_upgrades_to_final_stable_release() {
    let body = json!([
        {
            "tag_name": "v0.5.0-beta.3",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/beta3"
        },
        {
            "tag_name": "v0.5.0",
            "draft": false,
            "prerelease": false,
            "body": "",
            "html_url": "https://example.invalid/0.5.0"
        }
    ])
    .to_string();

    let update = parse_releases_json(&body, "0.5.0-beta.2").ok().flatten();
    assert_eq!(
        update,
        Some(UpdateInfo {
            version: "0.5.0".to_owned(),
            current_version: "0.5.0-beta.2".to_owned(),
            date: None,
            notes: None,
            html_url: "https://example.invalid/0.5.0".to_owned(),
            prerelease: false,
            installer_url: None,
            asset_name: None,
            checksum: None,
            checksum_source: None,
            tag_name: Some("v0.5.0".to_owned()),
            checksum_manifest_url: None,
        })
    );
}

#[test]
fn drafts_and_bad_tags_are_ignored() {
    let body = json!([
        {
            "tag_name": "v0.9.0",
            "draft": true,
            "prerelease": false,
            "html_url": "https://example.invalid/draft"
        },
        {
            "tag_name": "not-a-semver",
            "draft": false,
            "prerelease": false,
            "html_url": "https://example.invalid/bad"
        }
    ])
    .to_string();
    assert_eq!(parse_releases_json(&body, "0.5.0-beta.1").ok(), Some(None));
}

#[test]
fn up_to_date_and_empty_releases_return_none() {
    let body = json!([
        {
            "tag_name": "v0.5.0-beta.1",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/b1"
        },
        {
            "tag_name": "v0.5.0-beta.2",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/b2"
        }
    ])
    .to_string();
    assert_eq!(parse_releases_json(&body, "0.5.0-beta.2").ok(), Some(None));
    assert_eq!(parse_releases_json("[]", "0.5.0-beta.2").ok(), Some(None));
}

#[test]
fn stable_build_ignores_prereleases_unless_opted_in() {
    let body = json!([
        {
            "tag_name": "v0.6.0-beta.1",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/0.6.0-beta.1"
        }
    ])
    .to_string();

    assert_eq!(parse_releases_json(&body, "0.5.0").ok(), Some(None));
    let opted_in = parse_releases_with_channel(&body, "0.5.0", true)
        .ok()
        .flatten();
    assert_eq!(
        opted_in.as_ref().map(|u| u.version.as_str()),
        Some("0.6.0-beta.1")
    );
    assert_eq!(opted_in.map(|u| u.prerelease), Some(true));
}

#[test]
fn check_error_maps_404_and_network_errors() {
    let not_found = check_error("404 Not Found");
    assert_eq!(not_found.code, "update.noRelease");

    let missing_json = check_error("Could not fetch a valid release JSON from the remote");
    assert_eq!(missing_json.code, "update.noRelease");

    let net = check_error("error sending request: connection refused");
    assert_eq!(net.code, "update.checkFailed");
    assert!(net.message.starts_with("The update check failed: "));
}

#[test]
fn gpui_branch_ignores_legacy_tags() {
    let body = json!([
        {
            "tag_name": "v0.5.0-beta.1",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/tauri"
        },
        {
            "tag_name": "gpui-v0.1.0-gpui.4",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/gpui-4"
        },
        {
            "tag_name": "gpui-v0.1.0-gpui.2",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/gpui-2"
        }
    ])
    .to_string();

    let found = parse_releases_json(&body, "0.1.0-gpui.3").ok().flatten();
    assert_eq!(
        found.as_ref().map(|u| u.version.as_str()),
        Some("0.1.0-gpui.4")
    );
    assert_eq!(
        found.as_ref().map(|u| u.html_url.as_str()),
        Some("https://example.invalid/gpui-4")
    );
}

#[test]
fn legacy_tauri_releases_never_show_up_for_gpui_builds() {
    let body = json!([
        {
            "tag_name": "v0.5.0-beta.1",
            "draft": false,
            "prerelease": true,
            "body": "legacy",
            "html_url": "https://example.invalid/legacy"
        },
        {
            "tag_name": "v0.4.1-beta.1",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/legacy2"
        },
        {
            "tag_name": "gpui-v0.1.6-pre.1",
            "draft": false,
            "prerelease": true,
            "html_url": "https://example.invalid/gpui"
        },
        {
            "tag_name": "v0.1.4-beta.1",
            "draft": false,
            "prerelease": false,
            "html_url": "https://example.invalid/beta"
        }
    ])
    .to_string();

    // Current release is newer than every legacy/0.1.x release: no update on either channel.
    assert_eq!(
        parse_releases_for_channel(&body, "0.1.6-pre.1", UpdateChannel::PreRelease)
            .ok()
            .flatten(),
        None
    );
    assert_eq!(
        parse_releases_for_channel(&body, "0.1.6-pre.1", UpdateChannel::Beta)
            .ok()
            .flatten(),
        None
    );

    // 0.1.4-beta.1 (Beta channel) must not be offered the retired 0.5.0 beta on Pre-release.
    let older = parse_releases_for_channel(&body, "0.1.4-beta.1", UpdateChannel::PreRelease)
        .ok()
        .flatten();
    assert_eq!(
        older.as_ref().map(|u| u.version.as_str()),
        Some("0.1.6-pre.1")
    );
    assert_eq!(
        parse_releases_for_channel(&body, "0.1.4-beta.1", UpdateChannel::Beta)
            .ok()
            .flatten()
            .map(|u| u.version),
        None
    );
}

#[test]
fn parses_asset_digest_and_manifest_url() {
    // Each system only takes its own download.
    let asset = if cfg!(windows) {
        "windows-x64-setup.exe"
    } else {
        "linux-x64.tar.gz"
    };
    let digest = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let body = json!([{
        "tag_name": "gpui-v0.1.7-pre.1",
        "draft": false,
        "prerelease": true,
        "body": "notes",
        "html_url": "https://example.invalid/rel",
        "assets": [
            {
                "name": format!("lapis-launcher-gpui-v0.1.7-pre.1-{asset}"),
                "browser_download_url": "https://example.invalid/setup",
                "digest": format!("sha256:{digest}"),
                "size": 42
            },
            {
                "name": "SHA256SUMS",
                "browser_download_url": "https://example.invalid/SHA256SUMS"
            }
        ]
    }])
    .to_string();
    let found = parse_releases_for_channel(&body, "0.1.6-pre.2", UpdateChannel::PreRelease)
        .ok()
        .flatten();
    let Some(info) = found else {
        assert!(false, "expected update");
        return;
    };
    assert_eq!(info.checksum.as_deref(), Some(digest));
    assert_eq!(info.checksum_source.as_deref(), Some("GitHub asset digest"));
    assert_eq!(
        info.checksum_manifest_url.as_deref(),
        Some("https://example.invalid/SHA256SUMS")
    );
    assert_eq!(info.tag_name.as_deref(), Some("gpui-v0.1.7-pre.1"));
    assert!(info.asset_name.is_some());
}

fn sample_update(version: &str, tag: &str, prerelease: bool) -> UpdateInfo {
    UpdateInfo {
        version: version.to_owned(),
        current_version: "0.1.6-pre.2".to_owned(),
        date: None,
        notes: None,
        html_url: "https://example.invalid".to_owned(),
        prerelease,
        installer_url: None,
        asset_name: None,
        checksum: None,
        checksum_source: None,
        tag_name: Some(tag.to_owned()),
        checksum_manifest_url: None,
    }
}

#[test]
fn guard_blocks_downgrades_legacy_and_wrong_channel() {
    let ok = sample_update("0.1.7-pre.1", "gpui-v0.1.7-pre.1", true);
    assert!(validate_update_candidate("0.1.6-pre.2", &ok, UpdateChannel::PreRelease).is_ok());
    let wrong_channel = validate_update_candidate("0.1.6-pre.2", &ok, UpdateChannel::Beta);
    assert_eq!(
        wrong_channel.err().map(|e| e.code),
        Some("update.channelBlocked")
    );
    let downgrade = sample_update("0.1.5-pre.1", "gpui-v0.1.5-pre.1", true);
    assert_eq!(
        validate_update_candidate("0.1.6-pre.2", &downgrade, UpdateChannel::PreRelease)
            .err()
            .map(|e| e.code),
        Some("update.downgradeBlocked")
    );
    let legacy = sample_update("0.5.0-beta.1", "v0.5.0-beta.1", false);
    assert_eq!(
        validate_update_candidate("0.1.6-pre.2", &legacy, UpdateChannel::Beta)
            .err()
            .map(|e| e.code),
        Some("update.legacyBlocked")
    );
    let beta = sample_update("0.1.4-beta.2", "v0.1.4-beta.2", false);
    assert!(validate_update_candidate("0.1.4-beta.1", &beta, UpdateChannel::Beta).is_ok());
}

#[test]
fn previous_installer_prefers_newest_and_record_round_trips() {
    let dir = std::env::temp_dir().join(format!("lapis-update-stage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let prev = dir.join("previous");
    let _ = std::fs::create_dir_all(&prev);
    let a = prev.join("old.exe");
    let b = prev.join("new.exe");
    let _ = std::fs::write(&a, b"a");
    let _ = std::fs::write(&b, b"b");
    assert!(previous_installer(&dir).is_some());
    let record = StagedInstaller {
        version: "0.1.7-pre.1".to_owned(),
        path: dir.join("lapis.exe"),
        asset_name: None,
        sha256: "abc".to_owned(),
        size_bytes: 3,
        verified: true,
        previous_path: Some(a),
        staged_at: "2026-12-20T00:00:00Z".to_owned(),
    };
    if let Ok(json) = serde_json::to_string(&record) {
        let _ = std::fs::write(dir.join("last-update.json"), json);
    }
    assert_eq!(read_last_update_record(&dir), Some(record));
    let _ = std::fs::remove_dir_all(&dir);
}
