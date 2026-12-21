//! Per-game `lapis-discord` overrides dialog: every key left on "Inherit" is removed from
//! the override map so the game follows the global Discord settings.

use gpui::{
    App, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable, Size,
    alert::Alert,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
    theme::Theme,
};
use serde_json::{Map, Value, json};

use super::dialogs::{ModalCtx, make_input, modal_footer};
use super::discord_override::{
    DISCORD_EXT, insert_or_remove, line_preset, line_template, opt_bool, opt_str, opt_str_value,
    str_or,
};
use crate::state::LauncherState;

type Opt = (&'static str, &'static str);

const PRIVACY: &[Opt] = &[
    ("Full", "full"),
    ("Game only", "gameOnly"),
    ("Generic", "generic"),
    ("Off", "off"),
];
const LINE_PRESETS: &[Opt] = &[
    ("Title", "title"),
    ("Status", "status"),
    ("Achievements", "achievements"),
    ("Playtime", "playtime"),
    ("None", "none"),
    ("Custom", "custom"),
];
const MEMBER_LIST: &[Opt] = &[
    ("Game", "name"),
    ("Line 1", "line1"),
    ("Line 2", "line2"),
    ("App name", "appName"),
];
const TIMER: &[Opt] = &[("Session", "session"), ("None", "none"), ("Total", "total")];
const LARGE_IMAGE: &[Opt] = &[
    ("Cover", "cover"),
    ("Hero", "hero"),
    ("Icon", "icon"),
    ("Logo", "logo"),
];
const SMALL_IMAGE: &[Opt] = &[
    ("Lapis", "lapis"),
    ("Platform", "platform"),
    ("Device", "device"),
    ("None", "none"),
];
const CLICKABLE: &[Opt] = &[
    ("Off", "off"),
    ("Title", "title"),
    ("Line 2", "line2"),
    ("Art", "art"),
];
const NAME_MODE: &[Opt] = &[("Show game", "game"), ("Show Lapis", "lapis")];
const STEAM_FIELDS: &[Opt] = &[("None", "none"), ("Status", "status"), ("Keys", "keys")];
const UNRESOLVED: &[Opt] = &[("Hide", "hide"), ("Fallback", "fallback"), ("Raw", "raw")];
const BUTTON_KINDS: &[Opt] = &[
    ("None", "none"),
    ("Store", "store"),
    ("Website", "website"),
    ("PCGW", "pcgamingwiki"),
    ("Custom", "custom"),
];

fn opt_chips(
    prefix: &'static str,
    options: &[(&'static str, &'static str)],
    selected: &Option<String>,
    busy: bool,
    cx: &mut Context<DiscordOverrideDialog>,
    set: fn(&mut DiscordOverrideDialog, Option<String>),
) -> Div {
    let mut row = div().flex().items_center().flex_wrap().gap(px(4.0));
    row = row.child(
        Button::new((prefix, 0usize))
            .xsmall()
            .disabled(busy)
            .label("Inherit")
            .when(selected.is_none(), |b| b.primary())
            .when(selected.is_some(), |b| b.outline())
            .on_click(cx.listener(move |this, _, _, cx| {
                set(this, None);
                cx.notify();
            })),
    );
    for (idx, (label, value)) in options.iter().enumerate() {
        let on = selected.as_deref() == Some(*value);
        let value = *value;
        row = row.child(
            Button::new((prefix, idx + 1))
                .xsmall()
                .disabled(busy)
                .label(*label)
                .when(on, |b| b.primary())
                .when(!on, |b| b.outline())
                .on_click(cx.listener(move |this, _, _, cx| {
                    set(this, Some(value.to_owned()));
                    cx.notify();
                })),
        );
    }
    row
}

fn option_row(label: &'static str, control: impl IntoElement, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(label),
        )
        .child(control)
}

fn text_row(label: &'static str, input: &Entity<InputState>, theme: &Theme) -> Div {
    option_row(label, Input::new(input), theme)
}

#[allow(clippy::too_many_arguments)]
fn opt_bool_chips(
    prefix: &'static str,
    label: &'static str,
    on_label: &'static str,
    off_label: &'static str,
    selected: &Option<bool>,
    busy: bool,
    set: fn(&mut DiscordOverrideDialog, Option<bool>),
    cx: &mut Context<DiscordOverrideDialog>,
) -> Div {
    // Reuse the string chip renderer by mapping bools to "on"/"off".
    let as_str = selected.map(|b| if b { "on" } else { "off" });
    let mut row = div().flex().items_center().flex_wrap().gap(px(4.0));
    row = row.child(
        Button::new((prefix, 0usize))
            .xsmall()
            .disabled(busy)
            .label("Inherit")
            .when(as_str.is_none(), |b| b.primary())
            .when(as_str.is_some(), |b| b.outline())
            .on_click(cx.listener(move |this, _, _, cx| {
                set(this, None);
                cx.notify();
            })),
    );
    for (idx, (text, value)) in [(on_label, true), (off_label, false)]
        .into_iter()
        .enumerate()
    {
        let active = selected == &Some(value);
        row = row.child(
            Button::new((prefix, idx + 1))
                .xsmall()
                .disabled(busy)
                .label(text)
                .when(active, |b| b.primary())
                .when(!active, |b| b.outline())
                .on_click(cx.listener(move |this, _, _, cx| {
                    set(this, Some(value));
                    cx.notify();
                })),
        );
    }
    option_row(label, row, cx.theme())
}

/// Modal dialog for editing this game's `lapis-discord` overrides.
pub struct DiscordOverrideDialog {
    ctx: ModalCtx,
    original: Map<String, Value>,
    enabled: Option<bool>,
    privacy: Option<String>,
    hide_adult: Option<bool>,
    hide_unfocused: Option<bool>,
    party: Option<bool>,
    member_list: Option<String>,
    line1_preset: Option<String>,
    line2_preset: Option<String>,
    timer: Option<String>,
    large_image: Option<String>,
    small_image: Option<String>,
    clickable: Option<String>,
    name_mode: Option<String>,
    steam_fields: Option<String>,
    unresolved: Option<String>,
    app_id: Entity<InputState>,
    large_image_text: Entity<InputState>,
    small_image_text: Entity<InputState>,
    fallback_text: Entity<InputState>,
    line1_template: Entity<InputState>,
    line2_template: Entity<InputState>,
    steam_keys: Entity<InputState>,
    idle_minutes: Entity<InputState>,
    flash_seconds: Entity<InputState>,
    btn_kinds: [Option<String>; 2],
    btn_labels: [Entity<InputState>; 2],
    btn_urls: [Entity<InputState>; 2],
}

impl DiscordOverrideDialog {
    pub(super) fn new(
        state: Entity<LauncherState>,
        game_id: uuid::Uuid,
        original: Map<String, Value>,
        effective: Map<String, Value>,
        on_close: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let orig = original.clone();
        let eff = effective.clone();
        let app_id = opt_str(&orig, "applicationId").unwrap_or_default();
        let app_ph = format!(
            "Inherit: {}",
            str_or(&eff, "applicationId", "host application id")
        );
        let large_text = opt_str(&orig, "largeImageText").unwrap_or_default();
        let small_text = opt_str(&orig, "smallImageText").unwrap_or_default();
        let fallback_text = opt_str(&orig, "fallbackText").unwrap_or_default();
        let line1_tpl = line_template(&orig, "line1");
        let line2_tpl = line_template(&orig, "line2");
        let keys = orig
            .get("steamKeys")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let idle = match orig.get("idleHideMinutes") {
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Null) => "never".to_owned(),
            _ => String::new(),
        };
        let flash = match orig.get("achievementFlashSeconds") {
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Null) => "never".to_owned(),
            _ => String::new(),
        };
        let stored_buttons = orig.get("buttons").and_then(Value::as_array);
        let button_field = |slot: usize, key: &str| -> String {
            stored_buttons
                .and_then(|items| items.get(slot))
                .and_then(|item| item.get(key))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let mut btn_kinds: [Option<String>; 2] = [None, None];
        for (slot, kind) in btn_kinds.iter_mut().enumerate() {
            *kind = stored_buttons
                .and_then(|items| items.get(slot))
                .and_then(|item| item.get("kind"))
                .and_then(Value::as_str)
                .map(str::to_owned);
        }
        let btn1_label = button_field(0, "label");
        let btn1_url = button_field(0, "url");
        let btn2_label = button_field(1, "label");
        let btn2_url = button_field(1, "url");
        let line1_ph = format!("Inherit: {}", line_preset(&eff, "line1", "status"));
        let line2_ph = format!("Inherit: {}", line_preset(&eff, "line2", "none"));
        Self {
            ctx: ModalCtx::new(state, game_id, on_close),
            enabled: opt_bool(&orig, "enabled"),
            privacy: opt_str(&orig, "privacy"),
            hide_adult: opt_bool(&orig, "hideAdult"),
            hide_unfocused: opt_bool(&orig, "hideUnfocused"),
            party: opt_bool(&orig, "party"),
            member_list: opt_str(&orig, "memberList"),
            line1_preset: orig
                .get("line1")
                .map(|_| line_preset(&orig, "line1", "status")),
            line2_preset: orig
                .get("line2")
                .map(|_| line_preset(&orig, "line2", "none")),
            timer: opt_str(&orig, "timer"),
            large_image: opt_str(&orig, "largeImage"),
            small_image: opt_str(&orig, "smallImage"),
            clickable: opt_str(&orig, "clickable"),
            name_mode: opt_str(&orig, "name"),
            steam_fields: opt_str(&orig, "steamFields"),
            unresolved: opt_str(&orig, "unresolved"),
            app_id: make_input(&app_ph, &app_id, window, cx),
            large_image_text: make_input(
                &format!("Inherit: {}", str_or(&eff, "largeImageText", "{title}")),
                &large_text,
                window,
                cx,
            ),
            small_image_text: make_input(
                &format!("Inherit: {}", str_or(&eff, "smallImageText", "Lapis")),
                &small_text,
                window,
                cx,
            ),
            fallback_text: make_input(
                &format!("Inherit: {}", str_or(&eff, "fallbackText", "(none)")),
                &fallback_text,
                window,
                cx,
            ),
            line1_template: make_input(
                &format!("{line1_ph} template (when preset is Custom)"),
                &line1_tpl,
                window,
                cx,
            ),
            line2_template: make_input(
                &format!("{line2_ph} template (when preset is Custom)"),
                &line2_tpl,
                window,
                cx,
            ),
            steam_keys: make_input("Keys separated by commas", &keys, window, cx),
            idle_minutes: make_input("Inherit (minutes 1–1440, or never)", &idle, window, cx),
            flash_seconds: make_input("Inherit (seconds 1–300, or off)", &flash, window, cx),
            btn_kinds,
            btn_labels: [
                make_input("Button label", &btn1_label, window, cx),
                make_input("Button label", &btn2_label, window, cx),
            ],
            btn_urls: [
                make_input("https://…", &btn1_url, window, cx),
                make_input("https://…", &btn2_url, window, cx),
            ],
            original,
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ctx.busy {
            return;
        }
        match self.build_overrides(cx) {
            Ok(map) => {
                let backend = self.ctx.state.read(cx).backend.clone();
                let game_id = self.ctx.game_id;
                self.ctx.run_op(
                    window,
                    cx,
                    "Discord overrides saved",
                    "Discord override update failed",
                    false,
                    |d| &mut d.ctx,
                    async move {
                        backend
                            .set_game_extension_settings(game_id, DISCORD_EXT.to_owned(), map)
                            .await
                    },
                );
            }
            Err(msg) => {
                self.ctx.error = Some(msg);
                cx.notify();
            }
        }
    }

    fn build_overrides(&self, cx: &mut Context<Self>) -> Result<Map<String, Value>, String> {
        let mut map = self.original.clone();
        insert_or_remove(&mut map, "enabled", self.enabled.map(Value::Bool));
        insert_or_remove(&mut map, "privacy", opt_str_value(&self.privacy));
        insert_or_remove(&mut map, "hideAdult", self.hide_adult.map(Value::Bool));
        insert_or_remove(
            &mut map,
            "hideUnfocused",
            self.hide_unfocused.map(Value::Bool),
        );
        insert_or_remove(&mut map, "party", self.party.map(Value::Bool));
        insert_or_remove(&mut map, "memberList", opt_str_value(&self.member_list));
        insert_or_remove(&mut map, "timer", opt_str_value(&self.timer));
        insert_or_remove(&mut map, "largeImage", opt_str_value(&self.large_image));
        insert_or_remove(&mut map, "smallImage", opt_str_value(&self.small_image));
        insert_or_remove(&mut map, "clickable", opt_str_value(&self.clickable));
        insert_or_remove(&mut map, "name", opt_str_value(&self.name_mode));
        insert_or_remove(&mut map, "steamFields", opt_str_value(&self.steam_fields));
        insert_or_remove(&mut map, "unresolved", opt_str_value(&self.unresolved));

        let text_opt = |input: &Entity<InputState>, cx: &mut Context<Self>| {
            let text = input.read(cx).value().trim().to_string();
            (!text.is_empty()).then_some(text)
        };
        let app_id = text_opt(&self.app_id, cx);
        if let Some(id) = app_id.as_deref()
            && !((17..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(
                "Discord application id must be 17 to 20 digits (or empty to inherit).".into(),
            );
        }
        insert_or_remove(&mut map, "applicationId", app_id.map(Value::String));
        insert_or_remove(
            &mut map,
            "largeImageText",
            text_opt(&self.large_image_text, cx).map(Value::String),
        );
        insert_or_remove(
            &mut map,
            "smallImageText",
            text_opt(&self.small_image_text, cx).map(Value::String),
        );
        insert_or_remove(
            &mut map,
            "fallbackText",
            text_opt(&self.fallback_text, cx).map(Value::String),
        );

        for (key, preset, template_input) in [
            ("line1", &self.line1_preset, &self.line1_template),
            ("line2", &self.line2_preset, &self.line2_template),
        ] {
            match preset {
                None => {
                    map.remove(key);
                }
                Some(preset) => {
                    let template = template_input.read(cx).value().trim().to_string();
                    let mut line = Map::new();
                    line.insert("preset".into(), json!(preset));
                    if !template.is_empty() {
                        line.insert("template".into(), json!(template));
                    }
                    map.insert(key.to_owned(), Value::Object(line));
                }
            }
        }

        let keys = crate::user_details::split_csv(&self.steam_keys.read(cx).value());
        if keys.is_empty() {
            map.remove("steamKeys");
        } else {
            map.insert("steamKeys".into(), json!(keys));
        }

        let parse_minutes = self
            .idle_minutes
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        if parse_minutes.is_empty() {
            map.remove("idleHideMinutes");
        } else if matches!(parse_minutes.as_str(), "never" | "none" | "off") {
            map.insert("idleHideMinutes".into(), Value::Null);
        } else {
            let n: u32 = parse_minutes
                .parse()
                .map_err(|_| "Idle hide must be whole minutes or 'never'.")?;
            if !(1..=1440).contains(&n) {
                return Err("Idle hide minutes must be between 1 and 1440.".into());
            }
            map.insert("idleHideMinutes".into(), json!(n));
        }
        let flash = self
            .flash_seconds
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        if flash.is_empty() {
            map.remove("achievementFlashSeconds");
        } else if matches!(flash.as_str(), "never" | "none" | "off") {
            map.insert("achievementFlashSeconds".into(), Value::Null);
        } else {
            let n: u32 = flash
                .parse()
                .map_err(|_| "Achievement flash must be whole seconds or 'off'.")?;
            if !(1..=300).contains(&n) {
                return Err("Achievement flash seconds must be between 1 and 300.".into());
            }
            map.insert("achievementFlashSeconds".into(), json!(n));
        }

        let mut buttons: Vec<Value> = Vec::new();
        for slot in 0..2 {
            let label = self.btn_labels[slot].read(cx).value().trim().to_string();
            let url = self.btn_urls[slot].read(cx).value().trim().to_string();
            match self.btn_kinds[slot].as_deref() {
                None => {
                    if !label.is_empty() || !url.is_empty() {
                        return Err(format!("Pick a kind for button {}.", slot + 1));
                    }
                }
                Some("none") => buttons.push(json!({"kind": "none"})),
                Some(kind) => {
                    if kind == "custom" && (label.is_empty() || !url.starts_with("https://")) {
                        return Err(format!(
                            "Custom button {} needs a label and an https:// URL.",
                            slot + 1
                        ));
                    }
                    let mut obj = Map::new();
                    obj.insert("kind".into(), json!(kind));
                    if !label.is_empty() {
                        obj.insert("label".into(), json!(label));
                    }
                    if !url.is_empty() {
                        obj.insert("url".into(), json!(url));
                    }
                    buttons.push(Value::Object(obj));
                }
            }
        }
        if buttons.is_empty() {
            map.remove("buttons");
        } else {
            map.insert("buttons".into(), Value::Array(buttons));
        }
        Ok(map)
    }
}

impl Render for DiscordOverrideDialog {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let busy = self.ctx.busy;
        let mut body = div().flex().flex_col().gap(px(10.0));

        let general = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("General"),
            )
            .child(opt_bool_chips(
                "dc-enabled",
                "Show presence",
                "Show",
                "Hide",
                &self.enabled,
                busy,
                |this, v| this.enabled = v,
                cx,
            ))
            .child(option_row(
                "Privacy level",
                opt_chips("dc-privacy", PRIVACY, &self.privacy, busy, cx, |this, v| {
                    this.privacy = v
                }),
                &theme,
            ))
            .child(option_row(
                "Show the game's name",
                opt_chips(
                    "dc-name",
                    NAME_MODE,
                    &self.name_mode,
                    busy,
                    cx,
                    |this, v| this.name_mode = v,
                ),
                &theme,
            ))
            .child(opt_bool_chips(
                "dc-party",
                "Party size",
                "Show",
                "Hide",
                &self.party,
                busy,
                |this, v| this.party = v,
                cx,
            ))
            .child(text_row(
                "This game's Discord application id",
                &self.app_id,
                &theme,
            ));
        body = body.child(general);

        let content = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("Lines & text"),
            )
            .child(option_row(
                "Line 1 preset",
                opt_chips(
                    "dc-line1",
                    LINE_PRESETS,
                    &self.line1_preset,
                    busy,
                    cx,
                    |this, v| this.line1_preset = v,
                ),
                &theme,
            ))
            .child(text_row(
                "Line 1 custom template",
                &self.line1_template,
                &theme,
            ))
            .child(option_row(
                "Line 2 preset",
                opt_chips(
                    "dc-line2",
                    LINE_PRESETS,
                    &self.line2_preset,
                    busy,
                    cx,
                    |this, v| this.line2_preset = v,
                ),
                &theme,
            ))
            .child(text_row(
                "Line 2 custom template",
                &self.line2_template,
                &theme,
            ))
            .child(option_row(
                "Member-list text",
                opt_chips(
                    "dc-member",
                    MEMBER_LIST,
                    &self.member_list,
                    busy,
                    cx,
                    |this, v| this.member_list = v,
                ),
                &theme,
            ))
            .child(option_row(
                "Timer",
                opt_chips("dc-timer", TIMER, &self.timer, busy, cx, |this, v| {
                    this.timer = v
                }),
                &theme,
            ))
            .child(option_row(
                "Steam rich presence fields",
                opt_chips(
                    "dc-steam-fields",
                    STEAM_FIELDS,
                    &self.steam_fields,
                    busy,
                    cx,
                    |this, v| this.steam_fields = v,
                ),
                &theme,
            ))
            .child(text_row("Chosen Steam keys", &self.steam_keys, &theme))
            .child(option_row(
                "Unreadable #tokens",
                opt_chips(
                    "dc-unresolved",
                    UNRESOLVED,
                    &self.unresolved,
                    busy,
                    cx,
                    |this, v| this.unresolved = v,
                ),
                &theme,
            ))
            .child(text_row("Fallback text", &self.fallback_text, &theme));
        body = body.child(content);

        let filters = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("Filters"),
            )
            .child(opt_bool_chips(
                "dc-adult",
                "Hide adult games",
                "Hide",
                "Show",
                &self.hide_adult,
                busy,
                |this, v| this.hide_adult = v,
                cx,
            ))
            .child(opt_bool_chips(
                "dc-unfocused",
                "Hide when unfocused",
                "Hide",
                "Show",
                &self.hide_unfocused,
                busy,
                |this, v| this.hide_unfocused = v,
                cx,
            ))
            .child(text_row("Hide when idle", &self.idle_minutes, &theme))
            .child(text_row("Achievement flash", &self.flash_seconds, &theme));
        body = body.child(filters);

        let artwork = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.colors.foreground)
                    .child("Artwork & card"),
            )
            .child(option_row(
                "Large image",
                opt_chips(
                    "dc-large-image",
                    LARGE_IMAGE,
                    &self.large_image,
                    busy,
                    cx,
                    |this, v| this.large_image = v,
                ),
                &theme,
            ))
            .child(text_row(
                "Large image hover text",
                &self.large_image_text,
                &theme,
            ))
            .child(option_row(
                "Small image",
                opt_chips(
                    "dc-small-image",
                    SMALL_IMAGE,
                    &self.small_image,
                    busy,
                    cx,
                    |this, v| this.small_image = v,
                ),
                &theme,
            ))
            .child(text_row(
                "Small image hover text",
                &self.small_image_text,
                &theme,
            ))
            .child(option_row(
                "Clickable area",
                opt_chips(
                    "dc-clickable",
                    CLICKABLE,
                    &self.clickable,
                    busy,
                    cx,
                    |this, v| this.clickable = v,
                ),
                &theme,
            ));
        body = body.child(artwork);

        let buttons_card = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(10.0))
            .border_1()
            .border_color(theme.colors.border)
            .child(div().text_sm().text_color(theme.colors.foreground).child("Buttons"))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.colors.muted_foreground)
                    .child("Up to two links other people see on the card. Custom links need a label and an https:// URL."),
            );
        let mut buttons_card = buttons_card;
        for slot in 0..2 {
            let kind = self.btn_kinds[slot].clone();
            let mut row = div().flex().items_center().flex_wrap().gap(px(4.0)).child(
                Button::new(("dc-btn-kind", slot * 8))
                    .xsmall()
                    .disabled(busy)
                    .label("Inherit")
                    .when(kind.is_none(), |b| b.primary())
                    .when(kind.is_some(), |b| b.outline())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.btn_kinds[slot] = None;
                        cx.notify();
                    })),
            );
            for (idx, (label, value)) in BUTTON_KINDS.iter().enumerate() {
                let active = kind.as_deref() == Some(*value);
                let value = *value;
                row = row.child(
                    Button::new(("dc-btn-kind", slot * 8 + idx + 1))
                        .xsmall()
                        .disabled(busy)
                        .label(*label)
                        .when(active, |b| b.primary())
                        .when(!active, |b| b.outline())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.btn_kinds[slot] = Some(value.to_owned());
                            cx.notify();
                        })),
                );
            }
            buttons_card = buttons_card
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!("Button {}", slot + 1)),
                )
                .child(row)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().w(px(160.0)).child(Input::new(&self.btn_labels[slot])))
                        .child(div().flex_1().child(Input::new(&self.btn_urls[slot]))),
                );
        }
        body = body.child(buttons_card);

        let footer = modal_footer(
            "dc-override-cancel",
            "dc-override-save",
            if busy { "Saving…" } else { "Save Overrides" },
            false,
            busy,
            false,
            self.ctx.on_close.clone(),
            cx.listener(|this, _, w, cx| this.save(w, cx)),
        );
        div()
            .id("discord-override")
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(div().max_h(px(480.0)).overflow_y_scrollbar().child(body))
            .when_some(self.ctx.error.as_deref(), |d, msg| {
                d.child(
                    Alert::error("discord-override-error", msg.to_string()).with_size(Size::Small),
                )
            })
            .child(footer)
    }
}
