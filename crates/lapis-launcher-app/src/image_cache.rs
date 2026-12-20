//! Shared local-file and HTTP(S) image loader returning BGRA [`RenderImage`] frames for GPUI.
//!
//! Remote images are cached on disk under `<data_dir>/cache/images/<hash>` so restarts are
//! instant and repeat detail visits stay offline-friendly; decoding stays lazy and bounded.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui::RenderImage;
use image::Frame;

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
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(12)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        let bytes = agent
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
            let _ = std::fs::write(path, &bytes);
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
