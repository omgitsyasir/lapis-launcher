//! What friends would see, worked out as the `lapis-discord` extension does it.

use std::collections::BTreeMap;

use super::discord_activity::{PreviewImage, PreviewOptions, PreviewOutput};
use super::discord_config::DiscordForm;
use super::discord_facts::PreviewFacts;
use super::discord_preview_parts::*;
use super::discord_template::{Vars, name_field, preset_template, render, text_field};

/// What the game says the player is doing. A code without words shows as the options say.
fn status_text<'a>(facts: &'a PreviewFacts, options: &'a PreviewOptions) -> Option<&'a str> {
    if !facts.unreadable || facts.status.is_none() {
        return facts.status.as_deref();
    }
    match options.unresolved.as_str() {
        "hide" => None,
        "raw" => Some("#Status_InMatch"),
        _ => Some(&options.fallback_text),
    }
}

/// Renders the activity the extension would send for `form` + `facts` (or why it sends nothing).
pub fn render_presence(
    form: &DiscordForm,
    facts: &PreviewFacts,
    options: &PreviewOptions,
) -> PreviewOutput {
    let (rule_rank, matched) = matched_rules(form, facts);
    let idle_limit = form
        .idle_hide_minutes
        .filter(|minutes| facts.idle_seconds >= u64::from(*minutes) * 60);
    let away = |minutes: u32| format!("You have been away for {minutes} minutes.");
    if facts.browsing {
        if !form.enabled {
            return hidden_output(
                "off",
                "Showing what you play is turned off.".to_owned(),
                matched,
            );
        }
        if !form.browsing {
            return hidden_output(
                &form.privacy,
                "Showing that you are browsing is turned off.".to_owned(),
                matched,
            );
        }
        if form.privacy == "off" {
            return hidden_output(
                "off",
                "Friends see nothing at this level.".to_owned(),
                matched,
            );
        }
        if let Some(minutes) = idle_limit {
            return hidden_output(&form.privacy, away(minutes), matched);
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

    let forced_hidden = if !form.enabled {
        Some("Showing what you play is turned off.".to_owned())
    } else if facts.play_privately {
        Some("This session is private.".to_owned())
    } else if form.hide_adult && is_nsfw(facts) {
        Some("Adult games are hidden.".to_owned())
    } else if form.hide_unfocused && facts.focused == Some(false) {
        Some("Another window is in front.".to_owned())
    } else {
        idle_limit.map(away)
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
            "Friends see nothing at this level, or a rule hides this game.".to_owned(),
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
        .then(|| status_text(visible, options))
        .flatten()
        .map(str::trim)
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
            large_image: large_image(&form.large_image, visible, text_field(&visible.title)),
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
        large_image: large_image(&form.large_image, visible, large_text),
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
#[path = "discord_preview_tests.rs"]
mod tests;
