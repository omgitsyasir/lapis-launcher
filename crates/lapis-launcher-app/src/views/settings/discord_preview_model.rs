//! Pure Rich Presence preview model that mirrors the `lapis-discord` extension's
//! `build_effective` behavior from the current launcher form and sample or library facts.

use std::collections::BTreeMap;

use lapis_domain::{EffectiveDetails, GameEntity};

use super::discord_art::platform_asset_key;
use super::discord_config::{DiscordForm, MAX_URL_BYTES, url_is_sendable};
use super::discord_template::{
    Vars, format_playtime, label_field, name_field, preset_template, render, text_field,
};

/// Remote artwork URLs the extension may send (local files are never sent to Discord).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PreviewFacts {
    pub title: String,
    pub tags: Vec<String>,
    pub collections: Vec<String>,
    pub cover: Option<String>,
    pub hero: Option<String>,
    pub icon: Option<String>,
    pub logo: Option<String>,
    pub store_url: Option<String>,
    pub website_url: Option<String>,
    pub pcgamingwiki_url: Option<String>,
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
}

/// Steam-field filter settings read from the stored config that the form does not edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreviewOptions {
    pub steam_fields: String,
    pub steam_keys: Vec<String>,
}

impl Default for PreviewOptions {
    fn default() -> Self {
        Self {
            steam_fields: "status".to_owned(),
            steam_keys: Vec::new(),
        }
    }
}

/// A resolved Discord image reference: an external https URL or an uploaded asset key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct PreviewImage {
    pub value: String,
    pub is_url: bool,
    pub text: Option<String>,
}

impl PreviewImage {
    fn asset(key: &str, text: Option<String>) -> Self {
        Self {
            value: key.to_owned(),
            is_url: false,
            text,
        }
    }
}

/// One rendered button under the preview card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreviewButton {
    pub label: String,
    pub url: String,
}

/// The activity the extension would send for the current form and preview facts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PreviewOutput {
    pub privacy: String,
    pub hidden_reason: Option<String>,
    pub member_line: String,
    pub activity_name: String,
    pub details: Option<String>,
    pub state: Option<String>,
    pub timer_seconds: Option<u64>,
    pub large_image: PreviewImage,
    pub small_image: Option<PreviewImage>,
    pub party: Option<(u32, u32)>,
    pub buttons: Vec<PreviewButton>,
    pub skipped_buttons: Vec<String>,
    pub matched_rules: Vec<String>,
    pub flash: Option<String>,
    pub clickable: Vec<&'static str>,
    pub browsing: bool,
}

/// A sample game used when no library game is selected.
pub(crate) fn sample_facts(id: &str, device: Option<&str>) -> Option<PreviewFacts> {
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

fn remote_art(art: &Option<lapis_domain::ArtworkImage>) -> Option<String> {
    art.as_ref().and_then(|image| image.remote_url.clone())
}

fn steam_app_id_from_url(url: &str) -> Option<u32> {
    let rest = url.split("/app/").nth(1)?;
    rest.split(['/', '?', '#'])
        .next()
        .and_then(|id| id.parse::<u32>().ok())
}

fn link_with_label(game: &GameEntity, needles: &[&str]) -> Option<String> {
    game.user.links.iter().find_map(|link| {
        let label = link.label.to_lowercase();
        needles
            .iter()
            .any(|needle| label.contains(needle))
            .then(|| link.url.clone())
    })
}

/// Builds preview facts from a library game record (no network or launch required).
pub(crate) fn facts_from_game(game: &GameEntity, device: Option<&str>) -> PreviewFacts {
    let details = EffectiveDetails::of(game);
    let meta = &game.metadata;
    let store_url = meta
        .store_url
        .clone()
        .or_else(|| link_with_label(game, &["steam", "store", "buy"]));
    let website_url = meta
        .website
        .clone()
        .or_else(|| link_with_label(game, &["website", "official", "site"]));
    let pcgamingwiki_url = link_with_label(game, &["pcgamingwiki", "wiki"]);
    let steam_app_id = store_url
        .as_deref()
        .and_then(steam_app_id_from_url)
        .or_else(|| {
            game.user
                .links
                .iter()
                .find_map(|link| steam_app_id_from_url(&link.url))
        });
    PreviewFacts {
        title: details.title.clone(),
        tags: details.tags.clone(),
        collections: meta.collections.clone(),
        cover: remote_art(&details.cover),
        hero: remote_art(&details.background),
        icon: remote_art(&details.icon),
        logo: remote_art(&details.logo),
        store_url,
        website_url,
        pcgamingwiki_url,
        steam_app_id,
        platform: meta.platforms.first().cloned(),
        playtime_seconds: details.playtime_seconds,
        achievements: None,
        status: Some("In game".to_owned()),
        fields: Vec::new(),
        device: device.map(str::to_owned),
        party: None,
        last_achievement: None,
        focused: Some(true),
        idle_seconds: 0,
        play_privately: false,
        elapsed_seconds: 25 * 60,
        browsing: false,
    }
}

fn privacy_rank(privacy: &str) -> u8 {
    match privacy {
        "full" => 0,
        "gameOnly" => 1,
        "generic" => 2,
        _ => 3,
    }
}

fn privacy_key(rank: u8) -> &'static str {
    match rank {
        0 => "full",
        1 => "gameOnly",
        2 => "generic",
        _ => "off",
    }
}

/// Human-readable privacy label.
pub(crate) fn privacy_label(privacy: &str) -> &'static str {
    match privacy {
        "full" => "Full",
        "gameOnly" => "Game only",
        "generic" => "Generic",
        "off" => "Off",
        _ => "Full",
    }
}

fn has_tag(facts: &PreviewFacts, wanted: &str) -> bool {
    let wanted = wanted.trim().to_lowercase();
    facts
        .tags
        .iter()
        .any(|tag| tag.trim().to_lowercase() == wanted)
}

fn is_nsfw(facts: &PreviewFacts) -> bool {
    has_tag(facts, "nsfw") || has_tag(facts, "adult")
}

fn matched_rules(form: &DiscordForm, facts: &PreviewFacts) -> (u8, Vec<String>) {
    let mut rank = privacy_rank(&form.privacy);
    let mut matched = Vec::new();
    for rule in &form.rules {
        let hit = match rule.kind.as_str() {
            "tag" => has_tag(facts, &rule.value),
            "collection" => facts
                .collections
                .iter()
                .any(|name| name == rule.value.trim()),
            _ => false,
        };
        if hit {
            matched.push(format!(
                "{} “{}” → {}",
                if rule.kind == "tag" {
                    "Tag"
                } else {
                    "Collection"
                },
                rule.value.trim(),
                privacy_label(&rule.privacy)
            ));
            rank = rank.max(privacy_rank(&rule.privacy));
        }
    }
    (rank, matched)
}

fn sendable_link(url: Option<&String>) -> Option<String> {
    let url = url?.trim();
    (url_is_sendable(url) && url.chars().count() <= 256).then(|| url.to_owned())
}

fn large_image(choice: &str, facts: &PreviewFacts) -> String {
    let chosen = match choice {
        "hero" => &facts.hero,
        "icon" => &facts.icon,
        "logo" => &facts.logo,
        _ => &facts.cover,
    };
    [chosen, &facts.cover, &facts.hero, &facts.icon, &facts.logo]
        .into_iter()
        .flatten()
        .find(|url| url_is_sendable(url))
        .cloned()
        .unwrap_or_else(|| "lapis".to_owned())
}

fn small_image(
    form: &DiscordForm,
    facts: &PreviewFacts,
    device: Option<&str>,
    vars: &Vars,
) -> Option<PreviewImage> {
    match form.small_image.as_str() {
        "lapis" => Some(PreviewImage::asset(
            "lapis",
            text_field(&render(&form.small_image_text, vars)),
        )),
        "platform" => facts
            .platform
            .as_deref()
            .and_then(platform_asset_key)
            .map(|key| PreviewImage::asset(&key, facts.platform.as_deref().and_then(text_field))),
        "device" => device.map(|name| PreviewImage::asset("device", text_field(name))),
        _ => None,
    }
}

fn resolve_buttons(form: &DiscordForm, facts: &PreviewFacts) -> (Vec<PreviewButton>, Vec<String>) {
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for button in form.buttons.iter().take(2) {
        let (label, url) = match button.kind.as_str() {
            "store" => ("Store page".to_owned(), facts.store_url.clone()),
            "website" => ("Website".to_owned(), facts.website_url.clone()),
            "pcgamingwiki" => (
                "PCGamingWiki".to_owned(),
                facts.pcgamingwiki_url.clone().or_else(|| {
                    facts
                        .steam_app_id
                        .map(|id| format!("https://www.pcgamingwiki.com/api/appid.php?appid={id}"))
                }),
            ),
            "custom" => (button.label.clone(), Some(button.url.clone())),
            other => {
                skipped.push(format!("Unsupported button kind “{other}”"));
                continue;
            }
        };
        let Some(label) = label_field(&label) else {
            skipped.push("A button has no label".to_owned());
            continue;
        };
        match url {
            None => skipped.push(format!("{label}: this game/sample has no matching link")),
            Some(url) if !url_is_sendable(url.trim()) || url.len() > MAX_URL_BYTES => skipped.push(
                format!("{label}: link is not a sendable https URL (max {MAX_URL_BYTES} bytes)"),
            ),
            Some(url) => {
                if out.len() < 2 {
                    out.push(PreviewButton {
                        label,
                        url: url.trim().to_owned(),
                    });
                }
            }
        }
    }
    (out, skipped)
}

fn with_playtime(line2: &str, seconds: u64) -> String {
    let played = format!("{} played", format_playtime(seconds));
    if line2.trim().is_empty() {
        played
    } else {
        format!("{line2} · {played}")
    }
}

struct HeaderResult {
    activity_name: String,
    member_line: String,
}

fn header_fields(
    form: &DiscordForm,
    facts: &PreviewFacts,
    details: &mut Option<String>,
    state: &mut Option<String>,
) -> HeaderResult {
    let Some(title) = name_field(&facts.title) else {
        return HeaderResult {
            activity_name: "Lapis".to_owned(),
            member_line: "Playing Lapis".to_owned(),
        };
    };
    if form.name == "lapis" || form.member_list == "appName" {
        return HeaderResult {
            activity_name: "Lapis".to_owned(),
            member_line: "Playing Lapis".to_owned(),
        };
    }
    if details.as_deref().map(str::trim) == Some(title.as_str()) {
        *details = None;
    }
    if state.as_deref().map(str::trim) == Some(title.as_str()) {
        *state = None;
    }
    let member_text: String = match form.member_list.as_str() {
        "line1" => details.clone().unwrap_or_else(|| title.clone()),
        "line2" => state.clone().unwrap_or_else(|| title.clone()),
        _ => title.clone(),
    };
    HeaderResult {
        activity_name: title,
        member_line: format!("Playing {member_text}"),
    }
}

fn hidden_output(privacy: &str, reason: String, matched: Vec<String>) -> PreviewOutput {
    PreviewOutput {
        privacy: privacy.to_owned(),
        hidden_reason: Some(reason),
        member_line: "Playing Lapis".to_owned(),
        activity_name: "Lapis".to_owned(),
        large_image: PreviewImage::asset("lapis", Some("Lapis".to_owned())),
        matched_rules: matched,
        ..PreviewOutput::default()
    }
}

/// Asset keys the extension may reference for `form` + `facts` (deduplicated, with purpose).
/// External https art makes the large image a URL, but `lapis` stays as the fallback key.
pub(crate) fn required_asset_keys(
    form: &DiscordForm,
    facts: &PreviewFacts,
) -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = vec![(
        "lapis".to_owned(),
        "Lapis logo: large-image fallback, generic/browsing card, or small badge",
    )];
    let mut push = |key: String, purpose: &'static str| {
        if !out.iter().any(|(have, _)| have.eq_ignore_ascii_case(&key)) {
            out.push((key, purpose));
        }
    };
    match form.small_image.as_str() {
        "device" => {
            if facts.device.is_some() {
                push("device".to_owned(), "Small device badge");
            }
        }
        "platform" => {
            if let Some(key) = facts.platform.as_deref().and_then(platform_asset_key) {
                push(key, "Small platform badge");
            }
        }
        _ => {}
    }
    out
}

/// Renders the activity the extension would send for `form` + `facts` (or why it sends nothing).
pub(crate) fn render_presence(
    form: &DiscordForm,
    facts: &PreviewFacts,
    options: &PreviewOptions,
) -> PreviewOutput {
    let (rule_rank, matched) = matched_rules(form, facts);
    if facts.browsing {
        if !form.enabled {
            return hidden_output(
                "off",
                "Presence is disabled (Show presence is off).".to_owned(),
                matched,
            );
        }
        if !form.browsing {
            return hidden_output(
                &form.privacy,
                "Browsing presence is turned off (Show presence while browsing).".to_owned(),
                matched,
            );
        }
        if form.privacy == "off" {
            return hidden_output(
                "off",
                "Privacy level is Off, so nothing is shown.".to_owned(),
                matched,
            );
        }
        return PreviewOutput {
            privacy: form.privacy.clone(),
            member_line: "Playing Lapis".to_owned(),
            activity_name: "Lapis".to_owned(),
            details: Some("Browsing library".to_owned()),
            large_image: PreviewImage::asset("lapis", Some("Lapis".to_owned())),
            matched_rules: matched,
            browsing: true,
            ..PreviewOutput::default()
        };
    }

    let idle_limit = form
        .idle_hide_minutes
        .filter(|minutes| facts.idle_seconds >= u64::from(*minutes) * 60);
    let forced_hidden = if !form.enabled {
        Some("Presence is disabled (Show presence is off).".to_owned())
    } else if facts.play_privately {
        Some("Hidden because this run is private (play privately or HUD hidden).".to_owned())
    } else if form.hide_adult && is_nsfw(facts) {
        Some("Hidden by “Hide adult games” (the game is tagged NSFW/adult).".to_owned())
    } else if form.hide_unfocused && facts.focused == Some(false) {
        Some("Hidden by “Hide when unfocused”.".to_owned())
    } else {
        idle_limit
            .map(|minutes| format!("Hidden by “Hide when idle” ({minutes} min limit reached)."))
    };
    let rank = if forced_hidden.is_some() {
        3
    } else {
        rule_rank
    };
    let privacy = privacy_key(rank);
    if let Some(reason) = forced_hidden {
        return hidden_output("off", reason, matched);
    }
    if privacy == "off" {
        return hidden_output(
            "off",
            "Privacy level (or a matching rule) is Off, so nothing is shown.".to_owned(),
            matched,
        );
    }

    // Everything below only sees what this privacy level may show.
    let (full, game_only) = (privacy == "full", privacy == "gameOnly");
    let redacted = if game_only {
        PreviewFacts {
            title: facts.title.clone(),
            cover: facts.cover.clone(),
            hero: facts.hero.clone(),
            icon: facts.icon.clone(),
            logo: facts.logo.clone(),
            platform: facts.platform.clone(),
            elapsed_seconds: facts.elapsed_seconds,
            ..PreviewFacts::default()
        }
    } else {
        PreviewFacts::default()
    };
    let visible = if full { facts } else { &redacted };
    let status_allowed = options.steam_fields != "none";
    let status = status_allowed
        .then(|| visible.status.as_deref().map(str::trim))
        .flatten()
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let mut allowed_fields = BTreeMap::new();
    if full && options.steam_fields == "keys" {
        for key in &options.steam_keys {
            let lower = key.to_ascii_lowercase();
            if lower == "steam_display" {
                if let Some(text) = status.clone() {
                    allowed_fields.insert(key.clone(), text);
                }
            } else if !lower.starts_with("steam_")
                && let Some((_, value)) = visible
                    .fields
                    .iter()
                    .find(|(have, _)| have.eq_ignore_ascii_case(key))
            {
                allowed_fields.insert(key.clone(), value.clone());
            }
        }
    }
    let vars = Vars {
        title: name_field(&visible.title),
        status: if full { status } else { None },
        fields: allowed_fields,
        achievements: if full { visible.achievements } else { None },
        playtime_seconds: full.then_some(visible.playtime_seconds),
        session_seconds: full.then_some(visible.elapsed_seconds),
        // GameOnly passes only `title` in its template vars; the platform badge text uses facts.
        platform: if full { visible.platform.clone() } else { None },
        device: if full { visible.device.clone() } else { None },
    };
    let timer_seconds = (form.timer == "session").then_some(facts.elapsed_seconds);
    let large_key = large_image(&form.large_image, visible);
    let large_is_url = large_key.starts_with("https://");

    if privacy == "generic" {
        return PreviewOutput {
            privacy: privacy.to_owned(),
            member_line: "Playing Lapis".to_owned(),
            activity_name: "Lapis".to_owned(),
            details: Some("Playing a game".to_owned()),
            timer_seconds,
            large_image: PreviewImage::asset("lapis", Some("Lapis".to_owned())),
            matched_rules: matched,
            ..PreviewOutput::default()
        };
    }

    if game_only {
        let mut details = text_field(&visible.title);
        let mut state = None;
        let header = header_fields(form, facts, &mut details, &mut state);
        let small = small_image(form, visible, None, &vars);
        return PreviewOutput {
            privacy: privacy.to_owned(),
            member_line: header.member_line,
            activity_name: header.activity_name,
            details,
            state,
            timer_seconds,
            large_image: PreviewImage {
                value: large_key,
                is_url: large_is_url,
                text: text_field(&visible.title),
            },
            small_image: small,
            matched_rules: matched,
            ..PreviewOutput::default()
        };
    }

    // Full privacy.
    let flash = form
        .achievement_flash_seconds
        .filter(|seconds| *seconds > 0)
        .and(visible.last_achievement.as_deref())
        .map(|name| format!("Achievement unlocked: {}", name.trim()));
    let line1_raw = render(
        &preset_template(&form.line1_preset, &form.line1_template),
        &vars,
    );
    let mut line2_raw = flash.clone().unwrap_or_else(|| {
        render(
            &preset_template(&form.line2_preset, &form.line2_template),
            &vars,
        )
    });
    if form.timer == "total" {
        line2_raw = with_playtime(&line2_raw, visible.playtime_seconds);
    }
    let mut details = text_field(&line1_raw);
    let mut state = text_field(&line2_raw);
    let header = header_fields(form, facts, &mut details, &mut state);
    let large_text = text_field(&render(&form.large_image_text, &vars));
    let small = small_image(form, visible, visible.device.as_deref(), &vars);
    let (buttons, skipped_buttons) = resolve_buttons(form, visible);
    let link = sendable_link(visible.store_url.as_ref())
        .or_else(|| sendable_link(visible.website_url.as_ref()));
    let mut clickable = Vec::new();
    if link.is_some() {
        if form.clickable == "title" && details.is_some() {
            clickable.push("title");
        }
        if form.clickable == "line2" && state.is_some() {
            clickable.push("line2");
        }
        if form.clickable == "art" {
            clickable.push("art");
        }
    }
    let party = visible
        .party
        .filter(|(size, max)| *size >= 1 && size <= max)
        .filter(|_| form.party);

    PreviewOutput {
        privacy: privacy.to_owned(),
        member_line: header.member_line,
        activity_name: header.activity_name,
        details,
        state,
        timer_seconds,
        large_image: PreviewImage {
            value: large_key,
            is_url: large_is_url,
            text: large_text,
        },
        small_image: small,
        party,
        buttons,
        skipped_buttons,
        matched_rules: matched,
        flash,
        clickable,
        browsing: false,
        ..PreviewOutput::default()
    }
}

#[cfg(test)]
#[allow(clippy::field_reassign_with_default)]
mod tests {
    use super::*;
    use crate::views::settings::discord_config::{DiscordButton, DiscordRule};

    fn knight() -> PreviewFacts {
        sample_facts("hollow-knight", Some("Test PC")).unwrap_or_default()
    }

    fn options() -> PreviewOptions {
        PreviewOptions::default()
    }

    #[test]
    fn full_privacy_builds_lines_timer_art_party_and_buttons() {
        let mut form = DiscordForm::default();
        form.line2_preset = "playtime".to_owned();
        form.large_image_text = "{title} · {status}".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.privacy, "full");
        assert!(output.hidden_reason.is_none());
        assert_eq!(output.details.as_deref(), Some("Exploring Greenpath"));
        assert_eq!(output.state.as_deref(), Some("38 h played"));
        assert_eq!(output.timer_seconds, Some(3920));
        assert_eq!(
            output.large_image.value,
            "https://cdn.example.com/lapis/hollow-knight-cover.jpg"
        );
        assert!(output.large_image.is_url);
        assert_eq!(
            output.small_image.as_ref().map(|i| i.value.as_str()),
            Some("lapis")
        );
        assert_eq!(output.party, Some((1, 4)));
        assert_eq!(output.member_line, "Playing Hollow Knight");
        assert_eq!(output.buttons.len(), 1);
        assert_eq!(output.buttons[0].label, "Store page");
        assert_eq!(output.skipped_buttons.len(), 0);
    }

    #[test]
    fn privacy_levels_redact_content_like_the_extension() {
        let mut form = DiscordForm::default();
        form.privacy = "gameOnly".to_owned();
        let game_only = render_presence(&form, &knight(), &options());
        assert_eq!(game_only.privacy, "gameOnly");
        assert_eq!(game_only.details, None);
        assert_eq!(game_only.activity_name, "Hollow Knight");
        assert!(game_only.buttons.is_empty());
        assert!(game_only.party.is_none());

        form.privacy = "generic".to_owned();
        let generic = render_presence(&form, &knight(), &options());
        assert_eq!(generic.details.as_deref(), Some("Playing a game"));
        assert_eq!(generic.large_image.value, "lapis");
        assert_eq!(generic.member_line, "Playing Lapis");

        form.privacy = "off".to_owned();
        let off = render_presence(&form, &knight(), &options());
        assert!(off.hidden_reason.is_some());
        assert_eq!(off.privacy, "off");
    }

    #[test]
    fn rules_and_filters_can_hide_or_reduce_presence() {
        let mut form = DiscordForm::default();
        form.rules.push(DiscordRule {
            kind: "tag".into(),
            value: "nsfw".into(),
            privacy: "off".into(),
        });
        let nsfw = sample_facts("nsfw", None).unwrap_or_default();
        let hidden = render_presence(&form, &nsfw, &options());
        assert_eq!(hidden.privacy, "off");
        assert_eq!(hidden.matched_rules.len(), 1);
        assert!(hidden.hidden_reason.is_some());

        let mut filtered = DiscordForm::default();
        filtered.hide_adult = true;
        assert!(
            render_presence(&filtered, &nsfw, &options())
                .hidden_reason
                .is_some()
        );
        filtered.hide_unfocused = true;
        let mut unfocused = knight();
        unfocused.focused = Some(false);
        assert!(
            render_presence(&filtered, &unfocused, &options())
                .hidden_reason
                .is_some()
        );
        filtered.hide_unfocused = false;
        filtered.idle_hide_minutes = Some(15);
        let mut idle = knight();
        idle.idle_seconds = 15 * 60;
        assert!(
            render_presence(&filtered, &idle, &options())
                .hidden_reason
                .is_some()
        );
    }

    #[test]
    fn templates_and_tokens_render_and_deduplicate_the_title() {
        let mut form = DiscordForm::default();
        form.line1_preset = "title".to_owned();
        form.line2_preset = "custom".to_owned();
        form.line2_template = "{achievements} unlocked · {title}".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.details, None);
        assert_eq!(
            output.state.as_deref(),
            Some("24/63 unlocked · Hollow Knight")
        );
        assert_eq!(
            output.small_image.as_ref().and_then(|i| i.text.clone()),
            Some("Lapis".to_owned())
        );

        form.line2_preset = "custom".to_owned();
        form.line2_template = "{achievements} unlocked".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.state.as_deref(), Some("24/63 unlocked"));

        form.timer = "total".to_owned();
        form.line2_preset = "none".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.state.as_deref(), Some("38 h played"));
        assert_eq!(output.timer_seconds, None);
    }

    #[test]
    fn buttons_skip_unavailable_links_and_custom_buttons_validate() {
        let mut form = DiscordForm::default();
        form.buttons = vec![
            DiscordButton::preset("website"),
            DiscordButton::preset("pcgamingwiki"),
        ];
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.buttons.len(), 2);
        assert_eq!(output.buttons[0].label, "Website");
        assert!(output.buttons[1].url.contains("appid=367520"));

        form.buttons = vec![DiscordButton::preset("website")];
        let browsing = sample_facts("browsing", None).unwrap_or_default();
        assert!(
            render_presence(&form, &browsing, &options())
                .buttons
                .is_empty()
        );

        form.buttons = vec![DiscordButton {
            kind: "custom".into(),
            label: "Docs".into(),
            url: "https://example.com/docs".into(),
        }];
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(output.buttons.len(), 1);
        assert_eq!(output.buttons[0].url, "https://example.com/docs");

        form.buttons = vec![DiscordButton {
            kind: "custom".into(),
            label: "Bad".into(),
            url: "http://example.com".into(),
        }];
        let output = render_presence(&form, &knight(), &options());
        assert!(output.buttons.is_empty());
        assert_eq!(output.skipped_buttons.len(), 1);
    }

    #[test]
    fn browsing_and_flash_and_small_badges_work() {
        let mut form = DiscordForm::default();
        let browsing = sample_facts("browsing", None).unwrap_or_default();
        let output = render_presence(&form, &browsing, &options());
        assert_eq!(output.details.as_deref(), Some("Browsing library"));
        assert!(output.browsing);
        form.browsing = false;
        assert!(
            render_presence(&form, &browsing, &options())
                .hidden_reason
                .is_some()
        );

        form.browsing = true;
        form.achievement_flash_seconds = Some(10);
        form.line2_preset = "playtime".to_owned();
        let celeste = sample_facts("celeste", None).unwrap_or_default();
        let output = render_presence(&form, &celeste, &options());
        assert_eq!(
            output.state.as_deref(),
            Some("Achievement unlocked: Chapter Complete")
        );
        assert_eq!(
            output.flash.as_deref(),
            Some("Achievement unlocked: Chapter Complete")
        );

        form.achievement_flash_seconds = None;
        form.small_image = "platform".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(
            output.small_image.as_ref().map(|i| i.value.as_str()),
            Some("platform-steam")
        );
        form.small_image = "device".to_owned();
        let output = render_presence(&form, &knight(), &options());
        assert_eq!(
            output.small_image.as_ref().map(|i| i.value.as_str()),
            Some("device")
        );
    }

    #[test]
    fn steam_fields_none_hides_status_and_keys_limit_fields() {
        let mut form = DiscordForm::default();
        form.line1_preset = "status".to_owned();
        let none = PreviewOptions {
            steam_fields: "none".into(),
            steam_keys: Vec::new(),
        };
        let output = render_presence(&form, &knight(), &none);
        assert_eq!(output.details, None);

        form.line1_preset = "custom".to_owned();
        form.line1_template = "{field:gamemode} · {status}".to_owned();
        let keys = PreviewOptions {
            steam_fields: "keys".into(),
            steam_keys: vec!["gamemode".into()],
        };
        let output = render_presence(&form, &knight(), &keys);
        // In `keys` mode `{field:<key>}` is limited to listed keys; `{status}` still works.
        assert_eq!(
            output.details.as_deref(),
            Some("Exploration · Exploring Greenpath")
        );
    }

    #[test]
    fn required_asset_keys_cover_fallback_and_badges() {
        let mut form = DiscordForm::default();
        let keys = required_asset_keys(&form, &knight());
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].0, "lapis");
        form.small_image = "platform".to_owned();
        let keys = required_asset_keys(&form, &knight());
        assert!(keys.iter().any(|(key, _)| key == "platform-steam"));
        form.small_image = "device".to_owned();
        let keys = required_asset_keys(&form, &knight());
        assert!(keys.iter().any(|(key, _)| key == "device"));
        form.small_image = "none".to_owned();
        assert_eq!(required_asset_keys(&form, &knight()).len(), 1);
    }

    #[test]
    fn library_games_produce_facts_without_network() {
        let Ok(canonical) = lapis_domain::CanonicalId::parse("test:game") else {
            panic!("test canonical id must parse");
        };
        let game = GameEntity::new(canonical, "Test Game");
        let facts = facts_from_game(&game, Some("PC"));
        assert_eq!(facts.title, "Test Game");
        assert_eq!(facts.status.as_deref(), Some("In game"));
        assert_eq!(facts.device.as_deref(), Some("PC"));
        assert_eq!(
            steam_app_id_from_url("https://store.steampowered.com/app/123/foo"),
            Some(123)
        );
        assert!(sample_facts("missing", None).is_none());
    }
}
