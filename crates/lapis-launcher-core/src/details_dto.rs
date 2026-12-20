//! The wire shape of a game's store details; built from engine data by `details_map`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    pub canonical_id: String,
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
    pub progress: String,
    pub launch_profiles: Vec<LaunchProfile>,
    pub save_rules: Vec<SaveRule>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Art {
    pub cover: Option<String>,
    pub header: Option<String>,
    pub hero: Option<String>,
    pub logo: Option<String>,
    pub icon: Option<String>,
    pub logo_position: Option<LogoPosition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoPosition {
    pub pinned: String,
    pub width_pct: f64,
    pub height_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub score: f64,
    pub percent: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screenshot {
    pub thumb: String,
    pub full: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trailer {
    pub name: String,
    pub poster: Option<String>,
    pub webm: Option<String>,
    pub mp4: Option<String>,
    pub hls: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dlc {
    pub app_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub release_date: Option<String>,
    pub header: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Achievement {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub hidden: bool,
    pub percent: Option<f64>,
    pub tier: Option<String>,
    pub icon: Option<String>,
    pub icon_gray: Option<String>,
    pub unlocked: bool,
    /// When it was unlocked, as RFC 3339, when known.
    #[serde(default)]
    pub unlocked_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchProfile {
    pub name: String,
    pub executable: String,
    pub arguments: Vec<String>,
    pub requires_dlc: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveRule {
    pub location: String,
    pub pattern: String,
    pub recursive: bool,
    pub platforms: Option<String>,
    pub overrides: Vec<SaveOverride>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveOverride {
    pub os: String,
    pub location: String,
}
