#![allow(clippy::field_reassign_with_default)]

use super::*;
use crate::logic::discord_activity::Art;
use crate::logic::discord_config::{DiscordButton, DiscordRule};
use crate::logic::discord_facts::{facts_from_game, sample_facts};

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
    assert_eq!(output.large_image.art, Some(Art::Cover));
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
        ..options()
    };
    let output = render_presence(&form, &knight(), &none);
    assert_eq!(output.details, None);

    form.line1_preset = "custom".to_owned();
    form.line1_template = "{field:gamemode} · {status}".to_owned();
    let keys = PreviewOptions {
        steam_fields: "keys".into(),
        steam_keys: vec!["gamemode".into()],
        ..options()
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
    let game = lapis_domain::GameEntity::new(canonical, "Test Game");
    let facts = facts_from_game(&game, Some("PC"));
    assert_eq!(facts.title, "Test Game");
    assert_eq!(facts.status.as_deref(), Some("In game"));
    assert_eq!(facts.device.as_deref(), Some("PC"));
    assert!(sample_facts("missing", None).is_none());
}

#[test]
fn library_facts_follow_the_extension() {
    let canonical = lapis_domain::CanonicalId::parse("steam:367520").unwrap();
    let mut game = lapis_domain::GameEntity::new(canonical, "Knight");
    game.metadata.website = Some("https://example.com".into());
    let facts = facts_from_game(&game, None);
    assert_eq!(facts.steam_app_id, Some(367_520));
    assert_eq!(facts.store_url, None);
    // The running session counts towards the total.
    assert_eq!(facts.playtime_seconds, facts.elapsed_seconds);
}

#[test]
fn stepping_away_hides_browsing_too() {
    let mut form = DiscordForm::default();
    form.idle_hide_minutes = Some(5);
    let mut browsing = sample_facts("browsing", None).unwrap();
    browsing.idle_seconds = 5 * 60;
    let output = render_presence(&form, &browsing, &options());
    assert!(output.hidden_reason.is_some());
}

#[test]
fn an_unreadable_status_shows_as_chosen() {
    let form = DiscordForm::default();
    let mut facts = knight();
    facts.unreadable = true;
    let line = |unresolved: &str| {
        let options = PreviewOptions {
            unresolved: unresolved.into(),
            ..options()
        };
        render_presence(&form, &facts, &options).details
    };
    assert_eq!(line("hide"), None);
    assert_eq!(line("fallback").as_deref(), Some("In game"));
    assert!(line("raw").is_some_and(|text| text.starts_with('#')));
}
