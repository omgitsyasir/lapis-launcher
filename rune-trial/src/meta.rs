//! What the store knows about a game beyond its name and playtime.

use std::path::PathBuf;

use serde_json::Value;

use crate::steam::LogoSpot;

/// Enough screenshots for the media strip.
const SHOTS: usize = 8;

#[derive(Default)]
pub struct Meta {
    pub windows: bool,
    pub linux: bool,
    pub mac: bool,
    pub controller: bool,
    pub steam: bool,
    /// The store's app number and where it pins the logo.
    pub app: Option<u32>,
    pub logo: LogoSpot,
    /// Valve's Steam Deck rating: "verified", "playable" and so on.
    pub deck: Option<String>,
    pub trailers: Vec<Trailer>,
    pub screenshots: Vec<String>,
    pub tags: Vec<String>,
    pub details: crate::store::Details,
    pub publisher: String,
    /// The release day, as `YYYY-MM-DD`.
    pub released: String,
    pub store_url: Option<String>,
    pub install_dir: Option<PathBuf>,
}

pub struct Trailer {
    pub name: String,
    pub poster: Option<PathBuf>,
    pub stream: String,
}

impl Meta {
    pub fn read(document: &Value, media: &std::path::Path) -> Meta {
        let meta = &document["metadata"];
        let art = &document["artwork"];
        let items = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let platforms = items(&meta["platforms"]);
        let on = |name: &str| platforms.iter().any(|p| p == name);
        let deck = items(&meta["compatibility"])
            .iter()
            .find(|c| c["target"] == "steamdeck")
            .and_then(|c| c["level"].as_str().map(String::from));
        let trailers = items(&art["trailers"])
            .iter()
            .filter_map(|t| {
                Some(Trailer {
                    name: t["name"].as_str().unwrap_or("Trailer").into(),
                    poster: t["poster"]["localPath"].as_str().map(|p| media.join(p)),
                    stream: t["hls"].as_str()?.into(),
                })
            })
            .collect();
        let screenshots = items(&art["screenshots"])
            .iter()
            .filter_map(|s| s["full"]["remoteUrl"].as_str().map(String::from))
            .take(SHOTS)
            .collect();
        let app = items(&art["images"])
            .iter()
            .filter(|i| i["kind"] == "Header")
            .find_map(|i| {
                let url = i["remoteUrl"].as_str()?.split_once("/apps/")?.1;
                url.split('/').next()?.parse().ok()
            });
        Meta {
            app,
            logo: LogoSpot::default(),
            windows: on("windows"),
            linux: on("linux"),
            mac: on("macos"),
            controller: matches!(meta["controllerSupport"].as_str(), Some("full" | "partial")),
            steam: meta["source"].as_str().is_some_and(|s| s.contains("steam")),
            deck,
            trailers,
            screenshots,
            tags: Vec::new(),
            details: Default::default(),
            publisher: items(&meta["publishers"])
                .iter()
                .filter_map(Value::as_str)
                .take(2)
                .collect::<Vec<_>>()
                .join(", "),
            released: meta["releasedOn"]
                .as_str()
                .map(|d| d.chars().take(10).collect())
                .unwrap_or_default(),
            store_url: meta["storeUrl"].as_str().map(String::from),
            install_dir: None,
        }
    }
}
