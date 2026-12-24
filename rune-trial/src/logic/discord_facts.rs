//! What a preview is about: a sample game, or one from the library.

use lapis_domain::{ArtworkImage, EffectiveDetails, GameEntity};

/// How long ago a previewed library game started.
const SESSION: u64 = 25 * 60;

/// What the extension knows about a game and its run. Artwork is a web address: files on
/// this computer are never sent to Discord.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreviewFacts {
    pub title: String,
    pub tags: Vec<String>,
    pub collections: Vec<String>,
    pub cover: Option<String>,
    pub hero: Option<String>,
    pub icon: Option<String>,
    pub logo: Option<String>,
    pub store_url: Option<String>,
    pub website_url: Option<String>,
    pub steam_app_id: Option<u32>,
    pub platform: Option<String>,
    pub playtime_seconds: u64,
    pub achievements: Option<(u32, u32)>,
    pub status: Option<String>,
    pub fields: Vec<(String, String)>,
    pub device: Option<String>,
    pub party: Option<(u32, u32)>,
    pub last_achievement: Option<String>,
    pub focused: Option<bool>,
    pub idle_seconds: u64,
    pub play_privately: bool,
    pub elapsed_seconds: u64,
    pub browsing: bool,
    /// The game reports a status code that has no words.
    pub unreadable: bool,
}

/// A sample game used when no library game is selected.
pub fn sample_facts(id: &str, device: Option<&str>) -> Option<PreviewFacts> {
    let device = device.map(str::to_owned);
    let base = |title: &str, tags: &[&str], collections: &[&str]| PreviewFacts {
        title: title.to_owned(),
        tags: tags.iter().map(|s| (*s).to_owned()).collect(),
        collections: collections.iter().map(|s| (*s).to_owned()).collect(),
        device: device.clone(),
        focused: Some(true),
        ..PreviewFacts::default()
    };
    match id {
        "hollow-knight" => Some(PreviewFacts {
            cover: Some("https://cdn.example.com/lapis/hollow-knight-cover.jpg".to_owned()),
            hero: Some("https://cdn.example.com/lapis/hollow-knight-hero.jpg".to_owned()),
            icon: Some("https://cdn.example.com/lapis/hollow-knight-icon.jpg".to_owned()),
            store_url: Some("https://store.steampowered.com/app/367520".to_owned()),
            website_url: Some("https://www.hollowknight.com".to_owned()),
            steam_app_id: Some(367_520),
            platform: Some("Steam".to_owned()),
            playtime_seconds: 38 * 3600 + 20 * 60,
            achievements: Some((24, 63)),
            status: Some("Exploring Greenpath".to_owned()),
            fields: vec![("gamemode".to_owned(), "Exploration".to_owned())],
            party: Some((1, 4)),
            elapsed_seconds: 3920,
            ..base(
                "Hollow Knight",
                &["Metroidvania", "Indie", "Action"],
                &["Favorites", "Backlog"],
            )
        }),
        "celeste" => Some(PreviewFacts {
            cover: Some("https://cdn.example.com/lapis/celeste-cover.jpg".to_owned()),
            hero: Some("https://cdn.example.com/lapis/celeste-hero.jpg".to_owned()),
            icon: Some("https://cdn.example.com/lapis/celeste-icon.jpg".to_owned()),
            store_url: Some("https://store.steampowered.com/app/504230".to_owned()),
            steam_app_id: Some(504_230),
            platform: Some("Steam".to_owned()),
            playtime_seconds: 12 * 3600 + 5 * 60,
            achievements: Some((18, 32)),
            status: Some("Summit climb".to_owned()),
            last_achievement: Some("Chapter Complete".to_owned()),
            elapsed_seconds: 3 * 3600 + 42 * 60 + 7,
            ..base(
                "Celeste",
                &["Platformer", "Speedrun", "Indie"],
                &["Favorites"],
            )
        }),
        "nsfw" => Some(PreviewFacts {
            cover: Some("https://cdn.example.com/lapis/nsfw-sample-cover.jpg".to_owned()),
            store_url: Some("https://store.steampowered.com/app/999001".to_owned()),
            platform: Some("Steam".to_owned()),
            playtime_seconds: 2 * 3600,
            achievements: Some((5, 20)),
            status: Some("Chapter 3".to_owned()),
            elapsed_seconds: 950,
            ..base("Midnight Sample", &["NSFW", "Visual Novel"], &["Private"])
        }),
        "browsing" => Some(PreviewFacts {
            platform: Some("Windows".to_owned()),
            browsing: true,
            ..base("", &[], &[])
        }),
        _ => None,
    }
}

fn on_the_web(art: &Option<ArtworkImage>) -> Option<String> {
    let url = art.as_ref()?.remote_url.as_ref()?;
    url.starts_with("https://").then(|| url.clone())
}

/// The facts the extension would get for a library game, as if it had been running a while.
///
/// The store and website links come from the game's metadata alone: links the player added
/// reach the extension without a kind, so it never makes a button of them.
pub fn facts_from_game(game: &GameEntity, device: Option<&str>) -> PreviewFacts {
    let details = EffectiveDetails::of(game);
    let meta = &game.metadata;
    let steam = Some(&game.canonical_id).filter(|id| id.namespace() == "steam");
    PreviewFacts {
        title: details.title,
        tags: details.tags,
        collections: meta.collections.clone(),
        cover: on_the_web(&details.cover),
        hero: on_the_web(&details.background),
        icon: on_the_web(&details.icon),
        logo: on_the_web(&details.logo),
        store_url: meta.store_url.clone(),
        website_url: meta.website.clone(),
        steam_app_id: steam.and_then(|id| id.key().parse().ok()),
        platform: meta.platforms.first().cloned(),
        // The extension adds the running session to the recorded total.
        playtime_seconds: details.playtime_seconds.saturating_add(SESSION),
        status: Some("In game".to_owned()),
        device: device.map(str::to_owned),
        focused: Some(true),
        elapsed_seconds: SESSION,
        ..PreviewFacts::default()
    }
}
