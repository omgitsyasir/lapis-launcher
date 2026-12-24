//! Pictures from the store are downloaded once and kept; video never is.

use std::path::{Path, PathBuf};
use std::time::Duration;

const LIMIT: u64 = 16 << 20;
/// A server that never answers must not hold a thread for good.
const PATIENCE: Duration = Duration::from_secs(20);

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

/// The file a picture was kept in, if it was fetched before.
pub fn held(url: &str) -> Option<PathBuf> {
    let path = folder()?.join(name(url));
    path.is_file().then_some(path)
}

/// The cached bytes, downloading them on the first request. Blocks, so call it off the UI.
pub fn fetch(url: &str) -> Option<Vec<u8>> {
    let path = folder()?.join(name(url));
    if let Ok(bytes) = std::fs::read(&path) {
        return Some(bytes);
    }
    let request = ureq::get(url)
        .config()
        .timeout_global(Some(PATIENCE))
        .build();
    let mut response = request.call().ok()?;
    let body = response.body_mut().with_config().limit(LIMIT);
    let bytes = body.read_to_vec().ok()?;
    // A failed write only means downloading again next time.
    let _ = keep(&path, &bytes);
    Some(bytes)
}

/// Written beside its place first, so that a half-written picture is never read.
fn keep(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(folder)?;
    let mut part = tempfile::NamedTempFile::new_in(folder)?;
    std::io::Write::write_all(&mut part, bytes)?;
    part.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// The bytes of a picture that is a web address or a file here. Blocks.
pub fn read(source: &str) -> Option<Vec<u8>> {
    if crate::logic::user_details::is_web_url(source) {
        fetch(source)
    } else {
        std::fs::read(source).ok()
    }
}
