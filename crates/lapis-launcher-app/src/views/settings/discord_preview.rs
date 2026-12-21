//! Live Discord-style Rich Presence preview card and per-game/sample preview picker.

use gpui::{
    App, Context, Div, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{Disableable, Sizable, Size, StyledExt, button::Button, theme::Theme};
use uuid::Uuid;

use super::discord_config::{DiscordForm, preview_steam_config};
use super::discord_preview_model::{
    PreviewFacts, PreviewImage, PreviewOptions, PreviewOutput, facts_from_game, render_presence,
    sample_facts,
};
use super::{SettingsView, card_title, choice_chip, settings_card};
use crate::state::LauncherState;
use crate::widgets::{LapisIcon, brand_gem, status_pill};

const PREVIEW_SAMPLES: [(&str, &str); 5] = [
    ("Current game", "current"),
    ("Hollow Knight", "sample:hollow-knight"),
    ("Celeste", "sample:celeste"),
    ("NSFW sample", "sample:nsfw"),
    ("Browsing library", "browsing"),
];

/// Resolved preview target: its facts, display label, and whether it is the browsing scenario.
pub(super) struct PreviewSelection {
    pub facts: PreviewFacts,
    pub label: String,
    pub browsing: bool,
    pub note: Option<String>,
}

fn device_label(view: &SettingsView) -> String {
    view.devices
        .iter()
        .find(|d| d.is_this_device)
        .map(|d| d.name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "This PC".to_owned())
}

/// Resolves the selected preview game/sample into facts (no network, no launch).
pub(super) fn preview_selection(
    view: &SettingsView,
    state: &LauncherState,
    _cx: &App,
) -> PreviewSelection {
    let device = device_label(view);
    let choice = view.discord_ui.preview_choice.as_str();
    let sample = |id: &str, label: &str, note: Option<String>| {
        let facts = sample_facts(id, Some(&device)).unwrap_or_default();
        let browsing = facts.browsing;
        PreviewSelection {
            facts,
            label: label.to_owned(),
            browsing,
            note,
        }
    };
    if choice == "browsing" {
        return sample("browsing", "Browsing library sample", None);
    }
    if let Some(id) = choice.strip_prefix("sample:") {
        let facts = sample_facts(id, Some(&device))
            .unwrap_or_else(|| sample_facts("hollow-knight", Some(&device)).unwrap_or_default());
        let label = match id {
            "hollow-knight" => "Hollow Knight sample",
            "celeste" => "Celeste sample",
            "nsfw" => "NSFW sample",
            _ => "Sample game",
        };
        return PreviewSelection {
            browsing: facts.browsing,
            facts,
            label: label.to_owned(),
            note: None,
        };
    }
    let game = if choice == "current" {
        state
            .games
            .iter()
            .find(|g| g.state.is_running())
            .or_else(|| state.games.first())
    } else if let Some(raw) = choice.strip_prefix("game:") {
        Uuid::parse_str(raw)
            .ok()
            .and_then(|id| state.games.iter().find(|g| g.id == id))
    } else {
        None
    };
    match game {
        Some(game) => PreviewSelection {
            facts: facts_from_game(game, Some(&device)),
            label: format!("{} (library game)", game.title),
            browsing: false,
            note: (choice == "current").then(|| {
                if game.state.is_running() {
                    "Using the currently running game from your library.".to_owned()
                } else {
                    "No game is running, so the first library game is used.".to_owned()
                }
            }),
        },
        None => sample(
            "hollow-knight",
            "Hollow Knight sample",
            Some("No matching library game is loaded; showing the sample game instead.".to_owned()),
        ),
    }
}

/// Applies the preview-only scenario toggles (pretend unfocused / idle / private run).
fn apply_scenario(view: &SettingsView, selection: &mut PreviewSelection) {
    if selection.browsing {
        return;
    }
    if view.discord_ui.preview_unfocused {
        selection.facts.focused = Some(false);
    }
    if view.discord_ui.preview_idle {
        selection.facts.idle_seconds = 24 * 60 * 60;
    }
    if view.discord_ui.preview_private {
        selection.facts.play_privately = true;
    }
}

/// Builds the live preview from the current (possibly unsaved) form and preview selection.
pub(super) fn preview_output(
    view: &SettingsView,
    form: &DiscordForm,
    cx: &App,
) -> (PreviewSelection, PreviewOutput) {
    // Prefer the live text inputs (custom templates / hover texts) over the stored snapshot.
    let effective = view.read_discord_form(cx).unwrap_or_else(|| form.clone());
    let state = view.state.read(cx);
    let mut selection = preview_selection(view, state, cx);
    apply_scenario(view, &mut selection);
    let (steam_fields, steam_keys) = preview_steam_config(&view.discord_original);
    let options = PreviewOptions {
        steam_fields,
        steam_keys,
    };
    let output = render_presence(&effective, &selection.facts, &options);
    (selection, output)
}

fn format_timer(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    format!("{hours:02}:{minutes:02}:{secs:02}")
}

fn image_caption(label: &str, image: &PreviewImage) -> String {
    let source = if image.is_url {
        format!("external URL {}", image.value)
    } else {
        format!("asset key “{}”", image.value)
    };
    match image.text.as_deref() {
        Some(text) if !text.is_empty() => format!("{label}: {source} · hover “{text}”"),
        _ => format!("{label}: {source}"),
    }
}

fn image_tile(image: Option<&PreviewImage>, theme: &Theme) -> Div {
    let mut tile = div()
        .relative()
        .w(px(78.0))
        .h(px(78.0))
        .flex_shrink_0()
        .rounded(px(10.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.primary.opacity(0.14))
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = image {
        let is_lapis = !image.is_url && image.value.eq_ignore_ascii_case("lapis");
        if is_lapis {
            tile = tile.child(brand_gem(px(36.0)));
        } else {
            let caption = if image.is_url {
                "External\nart"
            } else {
                "Asset key"
            };
            tile = tile.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.colors.primary)
                            .child(caption),
                    )
                    .child(
                        div()
                            .px(px(4.0))
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(if image.is_url {
                                "https://…".to_owned()
                            } else {
                                image.value.clone()
                            }),
                    ),
            );
        }
    } else {
        tile = tile.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No image"),
        );
    }
    tile
}

fn small_badge(image: Option<&PreviewImage>, theme: &Theme) -> Option<Div> {
    let image = image?;
    let label = if !image.is_url && image.value.eq_ignore_ascii_case("lapis") {
        "L".to_owned()
    } else if image.is_url {
        "URL".to_owned()
    } else {
        image
            .value
            .chars()
            .take(3)
            .collect::<String>()
            .to_uppercase()
    };
    Some(
        div()
            .absolute()
            .right(px(4.0))
            .bottom(px(4.0))
            .w(px(24.0))
            .h(px(24.0))
            .rounded_full()
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.background)
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .font_semibold()
            .text_color(theme.colors.primary)
            .child(label),
    )
}

fn preview_card(output: &PreviewOutput, account: &str, accent: gpui::Hsla, theme: &Theme) -> Div {
    let name = account.trim();
    let name = if name.is_empty() { "Player" } else { name };
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "P".to_owned());
    let username = name.to_lowercase().replace(' ', "_");

    if let Some(reason) = output.hidden_reason.as_deref() {
        return div()
            .w(px(360.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(14.0))
            .rounded(px(12.0))
            .border_1()
            .border_color(theme.colors.border.opacity(0.85))
            .bg(theme.colors.muted.opacity(0.55))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(6.0))
                            .bg(theme.colors.warning.opacity(0.15))
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.colors.warning)
                            .child("Presence hidden"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.colors.muted_foreground)
                            .child(reason.to_owned()),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("Discord would show nothing for this game/run."),
            );
    }

    let mut info = div()
        .flex()
        .flex_col()
        .gap(px(1.0))
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_sm()
                .font_semibold()
                .text_color(theme.colors.foreground)
                .child(output.activity_name.clone()),
        );
    if let Some(details) = output.details.as_deref() {
        info = info.child(
            div()
                .text_xs()
                .text_color(theme.colors.foreground.opacity(0.85))
                .child(details.to_owned()),
        );
    }
    if let Some(state) = output.state.as_deref() {
        info = info.child(
            div()
                .text_xs()
                .text_color(theme.colors.foreground.opacity(0.85))
                .child(state.to_owned()),
        );
    }
    if let Some(seconds) = output.timer_seconds {
        info = info.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .pt(px(3.0))
                .text_xs()
                .font_semibold()
                .text_color(theme.colors.success)
                .child(
                    gpui_kit::component::Icon::new(LapisIcon::Gamepad)
                        .with_size(px(12.0))
                        .text_color(theme.colors.success),
                )
                .child(format_timer(seconds)),
        );
    }
    if let Some((size, max)) = output.party {
        info = info.child(
            div()
                .pt(px(2.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(format!("Party {size} of {max}")),
        );
    }

    let mut art = div()
        .relative()
        .flex_shrink_0()
        .child(image_tile(Some(&output.large_image), theme));
    if let Some(badge) = small_badge(output.small_image.as_ref(), theme) {
        art = art.child(badge);
    }

    let mut activity = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .w_full()
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(theme.colors.background.opacity(0.55))
        .child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(theme.colors.muted_foreground)
                .child("Playing"),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .w_full()
                .child(art)
                .child(info),
        );
    if !output.buttons.is_empty() {
        activity = activity.child(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(output.buttons.iter().enumerate().map(|(idx, button)| {
                    div()
                        .id(("discord-preview-button", idx))
                        .flex_1()
                        .min_w(px(130.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(7.0))
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.background.opacity(0.6))
                        .text_xs()
                        .font_medium()
                        .text_color(theme.colors.foreground)
                        .child(button.label.clone())
                })),
        );
    }

    div()
        .w(px(360.0))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border.opacity(0.85))
        .bg(theme.colors.popover)
        .shadow_lg()
        .child(
            div().relative().h(px(86.0)).w_full().bg(accent).child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(40.0))
                    .bg(gpui::linear_gradient(
                        180.0,
                        gpui::linear_color_stop(theme.colors.overlay.opacity(0.0), 0.0),
                        gpui::linear_color_stop(theme.colors.overlay.opacity(0.35), 1.0),
                    )),
            ),
        )
        .child(
            div()
                .relative()
                .px(px(16.0))
                .pb(px(14.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .relative()
                        .mt(px(-38.0))
                        .w(px(72.0))
                        .h(px(72.0))
                        .rounded_full()
                        .border_2()
                        .border_color(theme.colors.popover)
                        .bg(theme.colors.primary.opacity(0.35))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xl()
                        .font_bold()
                        .text_color(theme.colors.foreground)
                        .child(initial)
                        .child(
                            div()
                                .absolute()
                                .bottom(px(0.0))
                                .right(px(0.0))
                                .w(px(16.0))
                                .h(px(16.0))
                                .rounded_full()
                                .border_2()
                                .border_color(theme.colors.popover)
                                .bg(theme.colors.success),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_lg()
                                .font_bold()
                                .text_color(theme.colors.foreground)
                                .child(name.to_owned()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.colors.muted_foreground)
                                .child(username),
                        ),
                )
                .child(activity),
        )
}

/// Renders the same Discord popout-style activity card for a game's effective `lapis-discord`
/// settings map (used on the game Discord page).
pub(crate) fn render_game_discord_preview(
    game: &lapis_domain::GameEntity,
    effective: &serde_json::Map<String, serde_json::Value>,
    account: &str,
    device: Option<&str>,
    accent: gpui::Hsla,
    theme: &Theme,
) -> Div {
    let loaded = super::discord_config::load(&serde_json::Value::Object(effective.clone()));
    let facts = facts_from_game(game, device);
    let (steam_fields, steam_keys) = preview_steam_config(effective);
    let options = PreviewOptions {
        steam_fields,
        steam_keys,
    };
    let output = render_presence(&loaded.form, &facts, &options);
    preview_card(&output, account, accent, theme)
}

/// Renders the Live Rich Presence Preview card with selector, scenario toggles, and preview.
pub(super) fn render_preview_card(
    view: &SettingsView,
    form: &DiscordForm,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let state = view.state.read(cx);
    let account = state
        .identity
        .as_ref()
        .map(|id| id.account_name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Player".to_owned());
    let status = state.discord_status.clone();
    let library_games: Vec<(String, String)> = {
        let mut games: Vec<(String, String)> = state
            .games
            .iter()
            .map(|g| (g.id.to_string(), g.title.clone()))
            .collect();
        games.sort_by_key(|a| a.1.to_lowercase());
        games.truncate(12);
        games
    };
    let (selection, output) = preview_output(view, form, cx);
    let actual = match &status {
        Some(d) if d.showing => ("Actual Discord: presence showing", theme.colors.success),
        Some(d) if d.discord == "connected" => {
            ("Actual Discord: connected (idle/hidden)", theme.colors.info)
        }
        Some(d) if d.detected => (
            "Actual Discord: detected, not showing",
            theme.colors.warning,
        ),
        Some(_) => (
            "Actual Discord: not detected",
            theme.colors.muted_foreground,
        ),
        None => (
            "Actual Discord: status unknown",
            theme.colors.muted_foreground,
        ),
    };

    let mut choices = div().flex().items_center().flex_wrap().gap(px(6.0));
    for (idx, (label, value)) in PREVIEW_SAMPLES.iter().enumerate() {
        let value = *value;
        let active = view.discord_ui.preview_choice == value;
        choices = choices.child(
            choice_chip(("discord-preview-sample", idx), label, active, theme).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.discord_ui.preview_choice = value.to_owned();
                    cx.notify();
                }),
            ),
        );
    }
    for (idx, (id, title)) in library_games.into_iter().enumerate() {
        let value = format!("game:{id}");
        let active = view.discord_ui.preview_choice == value;
        let value_click = value.clone();
        choices = choices.child(
            choice_chip(("discord-preview-game", idx), &title, active, theme).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.discord_ui.preview_choice = value_click.clone();
                    cx.notify();
                }),
            ),
        );
    }

    let mut card = settings_card(theme)
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(card_title(
                            "Live Rich Presence Preview",
                            Some(
                                "Rendered live from the current form and the selected game or sample, following lapis-discord's privacy, template, redaction, image, party, and button rules. The preview is local-only; “Test presence” shows Browsing library in Discord without launching a game.",
                            ),
                            theme,
                        )),
                )
                .child(
                    Button::new("discord-preview-test")
                        .outline()
                        .with_size(Size::Small)
                        .flex_shrink_0()
                        .disabled(view.busy_discord)
                        .icon(gpui_kit::component::Icon::new(LapisIcon::Discord).with_size(px(13.0)))
                        .label("Test presence")
                        .on_click(cx.listener(|this, _, _, cx| this.test_discord_presence(cx))),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Preview game or sample"),
                )
                .child(choices),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child("Scenario:"),
                )
                .when(!selection.browsing, |row| {
                    row.child(scenario_chip(
                        "discord-preview-unfocused",
                        "Pretend unfocused",
                        view.discord_ui.preview_unfocused,
                        theme,
                        cx,
                        |ui| ui.preview_unfocused = !ui.preview_unfocused,
                    ))
                    .child(scenario_chip(
                        "discord-preview-idle",
                        "Pretend idle",
                        view.discord_ui.preview_idle,
                        theme,
                        cx,
                        |ui| ui.preview_idle = !ui.preview_idle,
                    ))
                    .child(scenario_chip(
                        "discord-preview-private",
                        "Private run",
                        view.discord_ui.preview_private,
                        theme,
                        cx,
                        |ui| ui.preview_private = !ui.preview_private,
                    ))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap(px(8.0))
                .child(status_pill(actual.0, actual.1))
                .child(status_pill(
                    format!("Preview: {}", selection.label),
                    theme.colors.primary,
                ))
                .child(status_pill(
                    format!("Effective privacy: {}", super::discord_preview_model::privacy_label(&output.privacy)),
                    theme.colors.info,
                )),
        );

    if let Some(note) = selection.note.as_deref() {
        card = card.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(note.to_owned()),
        );
    }

    card = card.child(preview_card(&output, &account, theme.colors.primary, theme));

    let mut notes = div().flex().flex_col().gap(px(3.0)).w_full();
    notes = notes.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(image_caption("Large image", &output.large_image)),
    );
    if let Some(small) = &output.small_image {
        notes = notes.child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(image_caption("Small image", small)),
        );
    }
    if !output.matched_rules.is_empty() {
        notes = notes.child(div().text_xs().text_color(theme.colors.info).child(format!(
            "Matched rules: {}",
            output.matched_rules.join("; ")
        )));
    }
    if !output.skipped_buttons.is_empty() {
        notes = notes.child(
            div()
                .text_xs()
                .text_color(theme.colors.warning)
                .child(format!(
                    "Buttons skipped: {}",
                    output.skipped_buttons.join("; ")
                )),
        );
    }
    if output.flash.is_some() {
        notes = notes.child(div().text_xs().text_color(theme.colors.info).child(
            "Achievement flash is active (the sample assumes an achievement was just unlocked).",
        ));
    }
    notes = notes.child(
        div()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(
                "Real games can differ: status/rich-presence text, party size, and achievements come from the running game and its Steam presence. Preview does not launch anything or contact Discord.",
            ),
    );
    card.child(notes)
}

fn scenario_chip(
    id: &'static str,
    label: &'static str,
    active: bool,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
    toggle: fn(&mut super::discord_ui::DiscordUi),
) -> Stateful<Div> {
    choice_chip(id, label, active, theme).on_click(cx.listener(move |this, _, _, cx| {
        toggle(&mut this.discord_ui);
        cx.notify();
    }))
}
