//! Game artwork: the launcher's cached Steam images, or a generated scene.

mod palette;
mod scenes;

use std::path::Path;

use image::imageops::FilterType;
use rune::Pixels;

pub use palette::Palette;

/// Steam's wide capsule, 616 x 353: enough for a shelf card.
pub const CARD: (u32, u32) = (616, 353);
/// The featured card's capsule, at Steam's double size.
const FEATURE: (u32, u32) = (1232, 706);
/// Steam's library hero, 3.1 : 1, sharp across a maximised 1440p window.
const HERO: (u32, u32) = (2560, 827);
pub const POSTER: (u32, u32) = (400, 600);
/// Small rows: downscaled properly rather than by the GPU, which would shimmer.
const THUMB: (u32, u32) = (224, 128);

pub struct Art {
    pub card: Pixels,
    pub poster: Pixels,
    pub hero: Pixels,
    pub thumb: Pixels,
    /// The double-size capsule, when Steam has one for this game.
    pub feature: Option<Pixels>,
    /// The game's transparent title art and its width over height.
    pub logo: Option<(Pixels, f32)>,
    pub palette: Palette,
    /// The first trailers' opening stills, in their order; `None` where there is none.
    pub stills: Vec<Option<Pixels>>,
}

/// Where each picture comes from.
#[derive(Default)]
pub struct Sources<'a> {
    pub card: Option<&'a Path>,
    pub feature: Option<&'a Path>,
    pub poster: Option<&'a Path>,
    pub hero: Option<&'a Path>,
    pub logo: Option<&'a Path>,
}

/// The cache's files have no extension, so the format comes from their contents.
pub fn open(path: &Path) -> Option<image::DynamicImage> {
    let reader = image::ImageReader::open(path).ok()?;
    reader.with_guessed_format().ok()?.decode().ok()
}

fn filled(img: &image::DynamicImage, (w, h): (u32, u32)) -> Vec<u8> {
    img.resize_to_fill(w, h, FilterType::CatmullRom)
        .into_rgba8()
        .into_raw()
}

/// Any image that is missing or unreadable is replaced by a generated scene.
pub fn load(title: &str, sources: Sources) -> Art {
    let scene = scenes::Scene::for_title(title);
    let sized = |img: Option<&image::DynamicImage>, size: (u32, u32)| {
        img.map_or_else(|| scene.paint(size.0, size.1), |img| filled(img, size))
    };
    let pixels = |(w, h): (u32, u32), rgba: Vec<u8>| Pixels::from_rgba(w, h, rgba);
    let large = sources.feature.and_then(open);
    let small = large.clone().or_else(|| sources.card.and_then(open));
    let card = sized(small.as_ref(), CARD);
    let palette = Palette::from_rgba(&card);
    let logo = sources.logo.and_then(open).map(|img| {
        let img = if img.width() > 1280 || img.height() > 720 {
            img.resize(1280, 720, FilterType::CatmullRom)
        } else {
            img
        };
        let img = img.into_rgba8();
        let (w, h) = img.dimensions();
        (Pixels::from_rgba(w, h, img.into_raw()), w as f32 / h as f32)
    });
    let poster = sources.poster.and_then(open);
    let hero = sources.hero.and_then(open);
    Art {
        thumb: pixels(THUMB, sized(small.as_ref(), THUMB)),
        feature: large.map(|img| pixels(FEATURE, filled(&img, FEATURE))),
        card: pixels(CARD, card),
        poster: pixels(POSTER, sized(poster.as_ref(), POSTER)),
        hero: pixels(HERO, sized(hero.as_ref(), HERO)),
        logo,
        palette,
        stills: Vec::new(),
    }
}

/// A trailer's still. `None` when it was never cached.
pub fn still(path: &Path) -> Option<Pixels> {
    let img = open(path)?;
    Some(Pixels::from_rgba(640, 360, filled(&img, (640, 360))))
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
