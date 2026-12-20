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
