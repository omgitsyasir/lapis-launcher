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
