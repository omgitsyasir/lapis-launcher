//! The pieces of a previewed card, as the extension puts them together.

use super::discord_activity::{Art, PreviewButton, PreviewImage, PreviewOutput};
use super::discord_art::platform_asset_key;
use super::discord_checks::url_is_sendable;
use super::discord_config::{DiscordForm, MAX_URL_BYTES};
use super::discord_facts::PreviewFacts;
use super::discord_template::{Vars, format_playtime, label_field, name_field, render, text_field};

pub fn privacy_rank(privacy: &str) -> u8 {
    match privacy {
        "full" => 0,
        "gameOnly" => 1,
        "generic" => 2,
        _ => 3,
    }
}

pub fn privacy_key(rank: u8) -> &'static str {
    match rank {
        0 => "full",
        1 => "gameOnly",
        2 => "generic",
        _ => "off",
    }
}

/// A privacy level as the options name it.
pub fn privacy_label(privacy: &str) -> &'static str {
    match privacy {
        "full" => "Everything",
        "gameOnly" => "Game only",
        "generic" => "Unnamed game",
        "off" => "Nothing",
        _ => "Everything",
    }
}

pub fn has_tag(facts: &PreviewFacts, wanted: &str) -> bool {
    let wanted = wanted.trim().to_lowercase();
    facts
        .tags
        .iter()
        .any(|tag| tag.trim().to_lowercase() == wanted)
}

pub fn is_nsfw(facts: &PreviewFacts) -> bool {
    has_tag(facts, "nsfw") || has_tag(facts, "adult")
}

pub fn matched_rules(form: &DiscordForm, facts: &PreviewFacts) -> (u8, Vec<String>) {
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

pub fn sendable_link(url: Option<&String>) -> Option<String> {
    let url = url?.trim();
    (url_is_sendable(url) && url.chars().count() <= 256).then(|| url.to_owned())
}

/// The chosen picture, else the first there is, else the Lapis logo.
pub fn large_image(choice: &str, facts: &PreviewFacts, text: Option<String>) -> PreviewImage {
    let all = [
        (Art::Cover, &facts.cover),
        (Art::Hero, &facts.hero),
        (Art::Icon, &facts.icon),
        (Art::Logo, &facts.logo),
    ];
    let chosen = match choice {
        "hero" => 1,
        "icon" => 2,
        "logo" => 3,
        _ => 0,
    };
    let sent = |(art, url): (Art, &Option<String>)| {
        let url = url.as_deref()?.trim();
        url_is_sendable(url).then(|| (art, url.to_owned()))
    };
    let found = sent(all[chosen]).or_else(|| all.into_iter().find_map(sent));
    match found {
        Some((art, value)) => PreviewImage {
            value,
            art: Some(art),
            text,
        },
        None => PreviewImage::asset("lapis", text),
    }
}

pub fn small_image(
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

pub fn resolve_buttons(
    form: &DiscordForm,
    facts: &PreviewFacts,
) -> (Vec<PreviewButton>, Vec<String>) {
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for button in form.buttons.iter().take(2) {
        let (label, url) = match button.kind.as_str() {
            "store" => ("Store page".to_owned(), facts.store_url.clone()),
            "website" => ("Website".to_owned(), facts.website_url.clone()),
            "pcgamingwiki" => (
                "PCGamingWiki".to_owned(),
                facts
                    .steam_app_id
                    .map(|id| format!("https://www.pcgamingwiki.com/api/appid.php?appid={id}")),
            ),
            "custom" => (button.label.clone(), Some(button.url.clone())),
            other => {
                skipped.push(format!("A link of an unknown kind (“{other}”) is left out"));
                continue;
            }
        };
        let Some(label) = label_field(&label) else {
            skipped.push("A link without a label is left out".to_owned());
            continue;
        };
        match url {
            None => skipped.push(format!("“{label}” is left out: this game has no such link")),
            Some(url) if !url_is_sendable(url.trim()) || url.len() > MAX_URL_BYTES => skipped.push(
                format!("“{label}” is left out: its address must start with https:// and have at most {MAX_URL_BYTES} bytes"),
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

pub fn with_playtime(line2: &str, seconds: u64) -> String {
    let played = format!("{} played", format_playtime(seconds));
    if line2.trim().is_empty() {
        played
    } else {
        format!("{line2} · {played}")
    }
}

pub struct HeaderResult {
    pub activity_name: String,
    pub member_line: String,
}

pub fn header_fields(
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

pub fn hidden_output(privacy: &str, reason: String, matched: Vec<String>) -> PreviewOutput {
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

/// The images the Discord application must hold for these options, and what each is for.
/// Artwork from the web needs none, but `lapis` stays the fallback.
pub fn required_asset_keys(
    form: &DiscordForm,
    facts: &PreviewFacts,
) -> Vec<(String, &'static str)> {
    let mut out: Vec<(String, &'static str)> = vec![(
        "lapis".to_owned(),
        "The Lapis logo: while browsing, for games without web artwork, and as the badge",
    )];
    let mut push = |key: String, purpose: &'static str| {
        if !out.iter().any(|(have, _)| have.eq_ignore_ascii_case(&key)) {
            out.push((key, purpose));
        }
    };
    match form.small_image.as_str() {
        "device" => {
            if facts.device.is_some() {
                push("device".to_owned(), "The device badge");
            }
        }
        "platform" => {
            if let Some(key) = facts.platform.as_deref().and_then(platform_asset_key) {
                push(key, "The platform badge");
            }
        }
        _ => {}
    }
    out
}
