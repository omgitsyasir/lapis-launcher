//! The part of `details.json` (the `GameDetails` shape of `src/lib/media-types.ts`)
//! that `seed_demo` reads. Unknown fields are ignored.

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Details {
    pub art: Art,
    pub short_description: Option<String>,
    pub about: Option<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub release_date: Option<String>,
    pub genres: Vec<String>,
    pub features: Vec<String>,
    pub controller_support: Option<String>,
    pub deck: Option<String>,
    pub build_id: Option<String>,
    pub review: Option<Review>,
    pub metacritic: Option<f64>,
    pub screenshots: Vec<Screenshot>,
    pub trailers: Vec<Trailer>,
    pub dlc: Vec<Dlc>,
    pub achievements: Vec<Achievement>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Art {
    pub cover: Option<String>,
    pub header: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    pub icon: Option<String>,
    pub logo_position: Option<Position>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub pinned: String,
    pub width_pct: f32,
    pub height_pct: f32,
}

#[derive(Debug, Deserialize)]
pub struct Review {
    pub score: f64,
    pub percent: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct Screenshot {
    pub thumb: String,
    pub full: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trailer {
    pub name: String,
    pub thumbnail: Option<String>,
    pub video: Option<String>,
    pub hls_url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dlc {
    pub app_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub release_date: Option<String>,
    pub header: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Achievement {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    pub percent: Option<f32>,
    pub icon: Option<String>,
    pub icon_gray: Option<String>,
}
