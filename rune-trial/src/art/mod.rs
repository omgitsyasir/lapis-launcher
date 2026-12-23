//! Game artwork: the launcher's cached Steam images, or a generated scene.

mod palette;
mod scenes;

use std::path::Path;

use image::imageops::FilterType;
use rune::Pixels;

pub use palette::Palette;

/// Steam's wide capsule, 616 x 353.
pub const CARD: (u32, u32) = (616, 353);
/// Steam's library hero, 3.1 : 1.
const HERO: (u32, u32) = (1920, 620);
pub const POSTER: (u32, u32) = (400, 600);

pub struct Art {
    pub card: Pixels,
    pub poster: Pixels,
    pub hero: Pixels,
    /// The game's transparent title art and its width over height.
    pub logo: Option<(Pixels, f32)>,
    pub palette: Palette,
    /// The trailers' opening stills, from the launcher's cache.
    pub stills: Vec<Pixels>,
}

/// Any image that is missing or unreadable is replaced by a generated scene.
pub fn load(title: &str, [card, poster, hero, logo]: [Option<&Path>; 4]) -> Art {
    let scene = scenes::Scene::for_title(title);
    let sized = |path: Option<&Path>, (w, h): (u32, u32)| {
        path.and_then(|p| image::open(p).ok()).map_or_else(
            || scene.paint(w, h),
            |img| {
                img.resize_to_fill(w, h, FilterType::Triangle)
                    .into_rgba8()
                    .into_raw()
            },
        )
    };
    let card = sized(card, CARD);
    let palette = Palette::from_rgba(&card);
    let logo = logo.and_then(|p| image::open(p).ok()).map(|img| {
        let img = img.resize(720, 320, FilterType::Triangle).into_rgba8();
        let (w, h) = img.dimensions();
        (Pixels::from_rgba(w, h, img.into_raw()), w as f32 / h as f32)
    });
    Art {
        card: Pixels::from_rgba(CARD.0, CARD.1, card),
        poster: Pixels::from_rgba(POSTER.0, POSTER.1, sized(poster, POSTER)),
        hero: Pixels::from_rgba(HERO.0, HERO.1, sized(hero, HERO)),
        logo,
        palette,
        stills: Vec::new(),
    }
}

/// A trailer's still. `None` when it was never cached.
pub fn still(path: &Path) -> Option<Pixels> {
    let img = image::open(path).ok()?;
    let img = img
        .resize_to_fill(640, 360, FilterType::Triangle)
        .into_rgba8();
    Some(Pixels::from_rgba(640, 360, img.into_raw()))
}

/// The Lapis gem for the title bar.
pub fn gem() -> Pixels {
    let bytes = include_bytes!("../../../crates/lapis-launcher-app/assets/brand/lapis-gem.png");
    image::load_from_memory(bytes).map_or_else(
        |_| Pixels::new(),
        |img| {
            let img = img.resize(96, 96, FilterType::Lanczos3).into_rgba8();
            let (w, h) = img.dimensions();
            Pixels::from_rgba(w, h, img.into_raw())
        },
    )
}
