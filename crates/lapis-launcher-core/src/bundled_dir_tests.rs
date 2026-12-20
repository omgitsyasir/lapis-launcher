use std::path::{Path, PathBuf};

use super::*;

fn only(found: &'static [&'static str]) -> impl Fn(&Path) -> bool {
    move |path: &Path| found.iter().any(|f| path == Path::new(f))
}

#[test]
fn the_resource_folder_wins() {
    let picked = pick_bundled_dir(
        Some(Path::new("res")),
        Some(Path::new("dev")),
        |_: &Path| true,
    );
    assert_eq!(picked, Some(Path::new("res").join("extensions")));
}

#[test]
fn a_missing_resource_folder_falls_back_to_the_dev_folder() {
    let picked = pick_bundled_dir(
        Some(Path::new("res")),
        Some(Path::new("dev")),
        only(&["dev"]),
    );
    assert_eq!(picked, Some(PathBuf::from("dev")));
}

#[test]
fn no_resource_folder_and_no_dev_folder_means_none() {
    assert_eq!(
        pick_bundled_dir(
            Some(Path::new("res")),
            Some(Path::new("dev")),
            |_: &Path| false
        ),
        None
    );
}

#[test]
fn no_resource_dir_and_no_dev_dir_means_none() {
    assert_eq!(pick_bundled_dir(None, None, |_: &Path| true), None);
    assert_eq!(
        pick_bundled_dir(None, Some(Path::new("dev")), only(&["dev"])),
        Some(PathBuf::from("dev"))
    );
}

#[test]
fn default_bundled_dir_checks_exe_resources_exe_dir_and_debug_workspace() {
    let exe = Path::new("app");
    let ws = Path::new("ws");
    let exe_res_ext = exe.join("resources").join("extensions");
    let exe_ext = exe.join("extensions");
    let ws_ext = ws.join("resources").join("extensions");
    let tauri_ext = ws.join("src-tauri").join("resources").join("extensions");

    let picked_res = pick_default_bundled_dir(Some(exe), Some(ws), true, |p| {
        p == exe_res_ext || p == ws_ext
    });
    assert_eq!(picked_res, Some(exe_res_ext));

    let picked_exe = pick_default_bundled_dir(Some(exe), Some(ws), true, |p| {
        p == exe_ext || p == ws_ext
    });
    assert_eq!(picked_exe, Some(exe_ext));

    let picked_ws = pick_default_bundled_dir(Some(exe), Some(ws), true, |p| {
        p == ws_ext || p == tauri_ext
    });
    assert_eq!(picked_ws, Some(ws_ext.clone()));

    let picked_tauri = pick_default_bundled_dir(Some(exe), Some(ws), true, |p| p == tauri_ext);
    assert_eq!(picked_tauri, Some(tauri_ext));

    let picked_release = pick_default_bundled_dir(Some(exe), Some(ws), false, |p| p == ws_ext);
    assert_eq!(picked_release, None);
}
