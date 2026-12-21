//! Shared local-file and HTTP(S) image loader returning BGRA [`RenderImage`] frames for GPUI.
//!
//! Remote images are cached on disk under `<data_dir>/cache/images/<hash>` so restarts are
//! instant and repeat detail visits stay offline-friendly; decoding stays lazy and bounded.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use gpui::RenderImage;
use image::Frame;

use crate::maintenance::evict_lru;

/// Default disk-cache cap (256 MiB) applied after each new cached image write.
pub const DEFAULT_IMAGE_CACHE_CAP_BYTES: u64 = 256 * 1024 * 1024;

static CACHE_CAP_BYTES: AtomicU64 = AtomicU64::new(DEFAULT_IMAGE_CACHE_CAP_BYTES);

/// Shared HTTP client so remote cover/detail images reuse TLS sessions and connection pools.
static HTTP_AGENT: OnceLock<ureq::Agent> = OnceLock::new();

fn http_agent() -> &'static ureq::Agent {
    HTTP_AGENT.get_or_init(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(12)))
            .build();
        ureq::Agent::new_with_config(config)
    })
}

/// Updates the active disk image cache cap (bytes; 0 = unlimited).
pub fn set_image_cache_cap_bytes(cap_bytes: u64) {
    CACHE_CAP_BYTES.store(cap_bytes, Ordering::Relaxed);
}

/// Current disk image cache cap in bytes (0 = unlimited).
pub fn image_cache_cap_bytes() -> u64 {
    CACHE_CAP_BYTES.load(Ordering::Relaxed)
}

/// Clears the app-managed image cache folder, returning bytes freed.
pub fn clear_image_cache(cache_root: Option<&Path>) -> u64 {
    match cache_root {
        Some(dir) => {
            crate::maintenance::clear_dir_files(&crate::maintenance::images_cache_dir(dir))
        }
        None => 0,
    }
}

/// Evicts least-recently-used cached images down to `cap_bytes`.
pub fn enforce_image_cache_cap(cache_root: Option<&Path>, cap_bytes: u64) -> u64 {
    match cache_root {
        Some(dir) => evict_lru(&crate::maintenance::images_cache_dir(dir), cap_bytes),
        None => 0,
    }
}

/// Removes the disk-cached copy of `source` (if any). Returns whether a file was removed.
pub fn remove_cached_image(cache_root: Option<&Path>, source: &str) -> bool {
    let Some(dir) = cache_root else {
        return false;
    };
    let path = dir
        .join("cache")
        .join("images")
        .join(format!("{:016x}.img", cache_key(source)));
    std::fs::remove_file(path).is_ok()
}

/// Cached state of an asynchronously decoded local or remote image.
pub enum CachedImage {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

fn cache_key(source: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in source.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn decode_bytes(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(rgba)])))
}

/// Loads a local file or remote URL, caching downloaded bytes under `cache_dir` when given.
pub fn load_render_image_cached(
    source: &str,
    cache_dir: Option<&Path>,
) -> Option<Arc<RenderImage>> {
    if source.starts_with("https://") || source.starts_with("http://") {
        let disk_path = cache_dir.map(|dir| {
            dir.join("cache")
                .join("images")
                .join(format!("{:016x}.img", cache_key(source)))
        });
        if let Some(path) = disk_path.as_deref()
            && let Ok(bytes) = std::fs::read(path)
            && let Some(img) = decode_bytes(&bytes)
        {
            return Some(img);
        }
        let bytes = http_agent()
            .get(source)
            .call()
            .ok()?
            .into_body()
            .with_config()
            .limit(6 * 1024 * 1024)
            .read_to_vec()
            .ok()?;
        if let Some(path) = disk_path {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&path, &bytes);
            if let Some(images_dir) = path.parent() {
                let cap = image_cache_cap_bytes();
                if cap > 0 {
                    let _ = evict_lru(images_dir, cap);
                }
            }
        }
        return decode_bytes(&bytes);
    }
    let path = Path::new(source);
    if !path.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    decode_bytes(&bytes)
}
