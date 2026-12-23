//! Hands a web address or a folder to Windows.

use std::path::Path;
use std::process::Command;

fn explorer(target: &std::ffi::OsStr) {
    // Nothing useful to do if Explorer cannot start.
    let _ = Command::new("explorer").arg(target).spawn();
}

/// Only web addresses: the text comes from a cache of other people's articles.
pub fn open_url(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") {
        explorer(url.as_ref());
    }
}

pub fn open_folder(path: &Path) {
    if path.is_dir() {
        explorer(path.as_os_str());
    }
}
