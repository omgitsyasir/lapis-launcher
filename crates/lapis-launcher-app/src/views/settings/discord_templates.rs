//! Built-in Discord Rich Presence activity templates (apply to the form, keep rules/buttons).

use super::discord_config::DiscordForm;

/// One ready-made look for the Rich Presence card.
pub(crate) struct ActivityTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub apply: fn(&mut DiscordForm),
}

fn minimal(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "full".to_owned();
    form.browsing = false;
    form.hide_adult = false;
    form.hide_unfocused = false;
    form.idle_hide_minutes = None;
    form.member_list = "name".to_owned();
    form.line1_preset = "none".to_owned();
    form.line1_template.clear();
    form.line2_preset = "none".to_owned();
    form.line2_template.clear();
    form.timer = "none".to_owned();
    form.large_image = "cover".to_owned();
    form.large_image_text = "{title}".to_owned();
    form.small_image = "none".to_owned();
    form.small_image_text.clear();
    form.clickable = "off".to_owned();
    form.name = "game".to_owned();
    form.party = false;
    form.achievement_flash_seconds = None;
}

fn full(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "full".to_owned();
    form.browsing = true;
    form.hide_adult = false;
    form.hide_unfocused = false;
    form.idle_hide_minutes = None;
    form.member_list = "name".to_owned();
    form.line1_preset = "status".to_owned();
    form.line1_template.clear();
    form.line2_preset = "playtime".to_owned();
    form.line2_template.clear();
    form.timer = "session".to_owned();
    form.large_image = "cover".to_owned();
    form.large_image_text = "{title}".to_owned();
    form.small_image = "lapis".to_owned();
    form.small_image_text = "Lapis".to_owned();
    form.clickable = "off".to_owned();
    form.name = "game".to_owned();
    form.party = true;
    form.achievement_flash_seconds = Some(10);
}

fn speedrun(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "full".to_owned();
    form.browsing = false;
    form.hide_adult = false;
    form.hide_unfocused = false;
    form.idle_hide_minutes = None;
    form.member_list = "line1".to_owned();
    form.line1_preset = "status".to_owned();
    form.line1_template.clear();
    form.line2_preset = "custom".to_owned();
    form.line2_template = "{playtime} played · {session}".to_owned();
    form.timer = "session".to_owned();
    form.large_image = "cover".to_owned();
    form.large_image_text = "{title}".to_owned();
    form.small_image = "platform".to_owned();
    form.small_image_text = "Platform".to_owned();
    form.clickable = "title".to_owned();
    form.name = "game".to_owned();
    form.party = true;
    form.achievement_flash_seconds = None;
}

fn achievement_hunter(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "full".to_owned();
    form.browsing = true;
    form.hide_adult = false;
    form.hide_unfocused = false;
    form.idle_hide_minutes = None;
    form.member_list = "name".to_owned();
    form.line1_preset = "custom".to_owned();
    form.line1_template = "{achievements} unlocked".to_owned();
    form.line2_preset = "playtime".to_owned();
    form.line2_template.clear();
    form.timer = "none".to_owned();
    form.large_image = "cover".to_owned();
    form.large_image_text = "{title}".to_owned();
    form.small_image = "platform".to_owned();
    form.small_image_text = "Platform".to_owned();
    form.clickable = "title".to_owned();
    form.name = "game".to_owned();
    form.party = true;
    form.achievement_flash_seconds = Some(10);
}

fn browsing_only(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "generic".to_owned();
    form.browsing = true;
    form.hide_adult = true;
    form.hide_unfocused = true;
    form.idle_hide_minutes = Some(15);
    form.member_list = "name".to_owned();
    form.line1_preset = "none".to_owned();
    form.line1_template.clear();
    form.line2_preset = "none".to_owned();
    form.line2_template.clear();
    form.timer = "none".to_owned();
    form.large_image = "logo".to_owned();
    form.large_image_text = "Lapis".to_owned();
    form.small_image = "none".to_owned();
    form.small_image_text.clear();
    form.clickable = "off".to_owned();
    form.name = "lapis".to_owned();
    form.party = false;
    form.achievement_flash_seconds = None;
}

fn privacy_first(form: &mut DiscordForm) {
    form.enabled = true;
    form.privacy = "generic".to_owned();
    form.browsing = true;
    form.hide_adult = true;
    form.hide_unfocused = true;
    form.idle_hide_minutes = Some(5);
    form.member_list = "name".to_owned();
    form.line1_preset = "none".to_owned();
    form.line1_template.clear();
    form.line2_preset = "none".to_owned();
    form.line2_template.clear();
    form.timer = "none".to_owned();
    form.large_image = "logo".to_owned();
    form.large_image_text = "Lapis".to_owned();
    form.small_image = "none".to_owned();
    form.small_image_text.clear();
    form.clickable = "off".to_owned();
    form.name = "lapis".to_owned();
    form.party = false;
    form.achievement_flash_seconds = None;
}

/// All templates in display order.
pub(crate) const TEMPLATES: &[ActivityTemplate] = &[
    ActivityTemplate {
        id: "minimal",
        name: "Minimal",
        description: "Just the game name and cover art, no timer, badge, party, or secondary lines.",
        apply: minimal,
    },
    ActivityTemplate {
        id: "full",
        name: "Full",
        description: "Status line, playtime, session timer, Lapis badge, party size, and achievement flashes.",
        apply: full,
    },
    ActivityTemplate {
        id: "speedrun",
        name: "Speedrun",
        description: "Session and playtime up front, platform badge, clickable title, and line 1 in member lists.",
        apply: speedrun,
    },
    ActivityTemplate {
        id: "achievement-hunter",
        name: "Achievement Hunter",
        description: "Unlocked achievement count as line 1, playtime as line 2, and achievement flashes.",
        apply: achievement_hunter,
    },
    ActivityTemplate {
        id: "browsing-only",
        name: "Browsing only",
        description: "Shows Browsing library with the Lapis logo while in-game presence stays generic and private.",
        apply: browsing_only,
    },
    ActivityTemplate {
        id: "privacy-first",
        name: "Privacy-first",
        description: "Generic “Playing a game” and Lapis logo, hides adult/unfocused/idle games, no buttons or party.",
        apply: privacy_first,
    },
];

/// Applies the template named `id` to `form`; rules and buttons are kept as-is.
pub(crate) fn apply_template(form: &mut DiscordForm, id: &str) -> bool {
    let Some(template) = TEMPLATES.iter().find(|t| t.id == id) else {
        return false;
    };
    (template.apply)(form);
    true
}

/// Finds a template by id.
pub(crate) fn template_by_id(id: &str) -> Option<&'static ActivityTemplate> {
    TEMPLATES.iter().find(|t| t.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::settings::discord_config::{DiscordButton, DiscordRule};

    #[test]
    fn every_template_applies_without_touching_rules_or_buttons() {
        for template in TEMPLATES {
            let mut form = DiscordForm::default();
            form.rules.push(DiscordRule {
                kind: "tag".into(),
                value: "NSFW".into(),
                privacy: "off".into(),
            });
            form.buttons = vec![DiscordButton::preset("website")];
            assert!(apply_template(&mut form, template.id));
            assert_eq!(form.rules.len(), 1);
            assert_eq!(form.buttons, vec![DiscordButton::preset("website")]);
            assert!(form.enabled);
        }
        let mut untouched = DiscordForm::default();
        assert!(!apply_template(&mut untouched, "missing"));
        assert_eq!(untouched, DiscordForm::default());
    }

    #[test]
    fn templates_set_distinctive_fields() {
        let mut form = DiscordForm::default();
        assert!(apply_template(&mut form, "minimal"));
        assert!(!form.browsing);
        assert_eq!(form.line1_preset, "none");
        assert_eq!(form.small_image, "none");
        assert!(!form.party);

        assert!(apply_template(&mut form, "speedrun"));
        assert_eq!(form.line2_preset, "custom");
        assert!(form.line2_template.contains("{session}"));
        assert_eq!(form.small_image, "platform");
        assert_eq!(form.member_list, "line1");

        assert!(apply_template(&mut form, "achievement-hunter"));
        assert_eq!(form.line1_preset, "custom");
        assert!(form.line1_template.contains("{achievements}"));
        assert_eq!(form.achievement_flash_seconds, Some(10));

        assert!(apply_template(&mut form, "browsing-only"));
        assert_eq!(form.privacy, "generic");
        assert!(form.browsing);
        assert!(form.hide_adult);
        assert_eq!(form.name, "lapis");

        assert!(apply_template(&mut form, "privacy-first"));
        assert_eq!(form.privacy, "generic");
        assert!(form.hide_unfocused);
        assert_eq!(form.idle_hide_minutes, Some(5));

        assert!(apply_template(&mut form, "full"));
        assert_eq!(form.privacy, "full");
        assert_eq!(form.line1_preset, "status");
        assert_eq!(form.line2_preset, "playtime");
        assert_eq!(form.small_image, "lapis");
    }
}
