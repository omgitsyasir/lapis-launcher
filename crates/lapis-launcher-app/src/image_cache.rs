//! Shared local-file and HTTP(S) image loader returning BGRA [`RenderImage`] frames for GPUI.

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

/// Decodes a local file path or fetches an `http(s)://` URL into a BGRA [`RenderImage`].
pub fn load_render_image(source: &str) -> Option<Arc<RenderImage>> {
    let bytes = if source.starts_with("https://") || source.starts_with("http://") {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(12)))
            .build();
        let agent = ureq::Agent::new_with_config(config);
        agent
            .get(source)
            .call()
            .ok()?
            .into_body()
            .with_config()
            .limit(6 * 1024 * 1024)
            .read_to_vec()
            .ok()?
    } else {
        let path = Path::new(source);
        if !path.is_file() {
            return None;
        }
        std::fs::read(path).ok()?
    };

    let mut rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(rgba)])))
}
