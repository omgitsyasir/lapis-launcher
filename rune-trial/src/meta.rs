//! What the store knows about a game beyond its name and playtime.

use std::path::PathBuf;

use lapis_domain::{GameLink, GameMetadata};
use serde_json::Value;

use crate::steam::LogoSpot;

/// More than any store sends; a page of its own scrolls through them.
const SHOTS: usize = 60;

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
    /// The screenshots at the size of a list: files here, or web addresses.
    pub screenshots: Vec<String>,
    /// The same ones at their full size.
    pub full_shots: Vec<String>,
    pub tags: Vec<String>,
    pub details: crate::store::Details,
    pub publisher: String,
    /// The release day, as `YYYY-MM-DD`.
    pub released: String,
    pub store_url: Option<String>,
    pub install_dir: Option<PathBuf>,
    /// Everything else the store says: ratings, languages, protection and so on.
    pub facts: GameMetadata,
    /// The player's own links.
    pub links: Vec<GameLink>,
    /// The player chose the tags, so the store's do not replace them.
    pub own_tags: bool,
    pub hidden: bool,
    /// Stands in for the title where games are sorted by it.
    pub sort_title: Option<String>,
    /// Web pictures the player chose that are not downloaded yet.
    pub unfetched: Vec<String>,
}

pub struct Trailer {
    pub name: String,
    pub poster: Option<PathBuf>,
    /// Plays here.
    pub hls: Option<String>,
    pub mp4: Option<String>,
    /// Opens in the browser.
    pub webm: Option<String>,
}

impl Trailer {
    /// The address to play it from, or else to open.
    pub fn playable(&self) -> Option<&str> {
        self.hls.as_deref().or(self.mp4.as_deref())
    }

    pub fn streams(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let all = [("HLS", &self.hls), ("MP4", &self.mp4), ("WebM", &self.webm)];
        all.into_iter()
            .filter_map(|(name, url)| Some((name, url.as_deref()?)))
    }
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
            .map(|t| {
                let stream = |kind: &str| t[kind].as_str().map(String::from);
                Trailer {
                    name: t["name"].as_str().unwrap_or("Trailer").into(),
                    poster: t["poster"]["localPath"].as_str().map(|p| media.join(p)),
                    hls: stream("hls"),
                    mp4: stream("mp4"),
                    webm: stream("webm"),
                }
            })
            .filter(|t| t.streams().next().is_some())
            .collect();
        let source = |image: &Value| {
            let file = image["localPath"].as_str().map(|p| media.join(p));
            let file = file
                .filter(|p| p.is_file())
                .map(|p| p.display().to_string());
            file.or_else(|| image["remoteUrl"].as_str().map(String::from))
        };
        let (screenshots, full_shots) = items(&art["screenshots"])
            .iter()
            .filter_map(|s| {
                let full = source(&s["full"])?;
                Some((source(&s["thumb"]).unwrap_or_else(|| full.clone()), full))
            })
            .take(SHOTS)
            .unzip();
        let id = document["canonicalId"].as_str().unwrap_or_default();
        let from_picture = || {
            items(&art["images"])
                .iter()
                .filter(|i| i["kind"] == "Header")
                .find_map(|i| {
                    let url = i["remoteUrl"].as_str()?.split_once("/apps/")?.1;
                    url.split('/').next()?.parse().ok()
                })
        };
        let app = id.strip_prefix("steam:").and_then(|app| app.parse().ok());
        let app = app.or_else(from_picture);
        let own_tags = !document["user"]["tags"].is_null();
        let words = |v: &Value| -> Vec<String> {
            let words = items(v);
            words
                .iter()
                .filter_map(|w| w.as_str().map(String::from))
                .collect()
        };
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
            full_shots,
            tags: words(&meta["tags"]),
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
            facts: serde::Deserialize::deserialize(meta).unwrap_or_default(),
            links: serde::Deserialize::deserialize(&document["user"]["links"]).unwrap_or_default(),
            own_tags,
            hidden: document["user"]["hidden"] == true,
            sort_title: document["user"]["sortTitle"].as_str().map(String::from),
            unfetched: Vec::new(),
        }
    }
}
