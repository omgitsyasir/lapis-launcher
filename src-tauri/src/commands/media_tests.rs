use std::path::{Path, PathBuf};

use super::{asset, folder_name, read, read_all};

/// A fresh media folder under the temp directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("lapis-media-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn write(&self, folder: &str, json: &str) {
        let dir = self.0.join("media").join(folder);
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(dir.join("media.json"), json));
        assert!(written.is_ok(), "could not write the fixture: {written:?}");
    }

    fn media(&self) -> PathBuf {
        self.0.join("media")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sidecar(cover: &str, hero: &str, shot: &str) -> String {
    serde_json::json!({
        "canonicalId": "steam:1",
        "art": { "cover": cover, "header": null, "hero": hero, "logo": null, "icon": null,
                 "logoPosition": null },
        "developers": [], "publishers": [], "genres": [], "features": [],
        "screenshots": [{ "thumb": "assets/a.jpg", "full": shot }],
        "trailers": [], "dlc": [], "achievements": [], "progress": "unknown",
        "launchProfiles": [], "saveRules": []
    })
    .to_string()
}

#[test]
fn a_canonical_id_cannot_leave_the_media_folder() {
    assert_eq!(folder_name("steam:620").as_deref(), Some("steam_620"));
    for bad in [
        "steam:..",
        "steam:../x",
        "steam:a/b",
        "steam:a\\b",
        "../steam:1",
        "Steam:1",
        "steam:",
        ":1",
        "steam",
    ] {
        assert_eq!(folder_name(bad), None, "{bad}");
    }
    let scratch = Scratch::new("id");
    scratch.write(
        "steam_1",
        &sidecar("assets/a.jpg", "assets/b.jpg", "assets/a.jpg"),
    );
    assert!(read(&scratch.media(), "steam:../steam_1").is_none());
}

#[test]
fn asset_paths_that_climb_or_are_absolute_are_dropped() {
    let folder = Path::new("media");
    for bad in [
        "../secret",
        "assets/../../secret",
        "assets\\..\\secret",
        "/etc/passwd",
        "\\\\server\\share",
        "C:\\secret",
        "C:secret",
        "",
    ] {
        assert_eq!(asset(folder, bad), None, "{bad}");
    }
    let scratch = Scratch::new("asset");
    scratch.write(
        "steam_1",
        &sidecar("assets/a.jpg", "../../secret", "/abs.jpg"),
    );
    let found = read(&scratch.media(), "steam:1");
    let expected = scratch.media().join("steam_1").join("assets").join("a.jpg");
    assert_eq!(
        found.as_ref().and_then(|d| d.art.cover.as_deref()),
        expected.to_str()
    );
    assert!(found
        .as_ref()
        .is_some_and(|d| d.art.hero.is_none() && d.screenshots.is_empty()));
}

#[test]
fn a_missing_or_malformed_sidecar_gives_no_entry() {
    let scratch = Scratch::new("malformed");
    scratch.write("steam_1", "{ not json");
    scratch.write("steam_2", "{}");
    scratch.write(
        "steam_3",
        &sidecar("assets/a.jpg", "assets/b.jpg", "assets/a.jpg"),
    );
    let ids = ["steam:1", "steam:2", "steam:3", "steam:4"].map(str::to_owned);
    let found = read_all(&scratch.media(), ids.to_vec());
    assert_eq!(found.keys().collect::<Vec<_>>(), ["steam:3"]);
}
