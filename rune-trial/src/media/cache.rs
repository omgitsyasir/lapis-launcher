//! Pictures from the store are downloaded once and kept; video never is.

use std::path::PathBuf;

const LIMIT: u64 = 16 << 20;

fn folder() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(
        PathBuf::from(local)
            .join("dev.lapis.rune-trial")
            .join("media"),
    )
}

/// FNV-1a, so a URL always names the same file.
fn name(url: &str) -> String {
    let hash = url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    format!("{hash:016x}.img")
}

/// The cached bytes, downloading them on the first request. Blocks, so call it off the UI.
pub fn fetch(url: &str) -> Option<Vec<u8>> {
    let path = folder()?.join(name(url));
    if let Ok(bytes) = std::fs::read(&path) {
        return Some(bytes);
    }
    let mut response = ureq::get(url).call().ok()?;
    let body = response.body_mut().with_config().limit(LIMIT);
    let bytes = body.read_to_vec().ok()?;
    if std::fs::create_dir_all(path.parent()?).is_ok() {
        // A failed write only means downloading again next time.
        let _ = std::fs::write(&path, &bytes);
    }
    Some(bytes)
}
