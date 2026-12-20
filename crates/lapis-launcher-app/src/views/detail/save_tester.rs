//! Save path rule tester/preview: dry-runs path patterns with the engine's test_config_path,
//! loads provider save/config suggestions, and previews matched files before launching.

use gpui::{
    AppContext, Context, Div, Entity, Hsla, IntoElement, ParentElement, Styled, Window, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use lapis_domain::{ConfigPathRule, GameEntity, SavePathRule};
use lapis_engine::{
    ConfigPathTest, RuleSuggestion, RuleSuggestions, SaveSuggestions, SuggestedKind,
};

use super::{GameDetailView, detail_card, lucide_icon};
use crate::runtime::spawn_with_result;
use crate::state::ToastTone;
use crate::widgets::{format_bytes, status_pill};

pub struct SaveTesterState {
    pub pattern_input: Entity<InputState>,
    pub testing: bool,
    pub result: Option<Result<ConfigPathTest, String>>,
    pub suggesting: bool,
    pub suggestions: Option<Result<(SaveSuggestions, RuleSuggestions), String>>,
}

impl SaveTesterState {
    pub fn new(window: &mut Window, cx: &mut Context<GameDetailView>) -> Self {
        let pattern_input = cx.new(|cx| {
            let mut input = InputState::new(window, cx);
            input.set_placeholder(
                "Path pattern, e.g. {InstallDir}/Saves/*.sav or %APPDATA%/Game",
                window,
                cx,
            );
            input
        });
        Self {
            pattern_input,
            testing: false,
            result: None,
            suggesting: false,
            suggestions: None,
        }
    }
}

/// Builds a glob pattern for a save rule so the dry-run tester can preview its files.
pub fn save_rule_pattern(rule: &SavePathRule) -> String {
    let base = rule.path.trim_end_matches(['/', '\\']);
    match rule.include.first().filter(|p| !p.trim().is_empty()) {
        Some(first) if rule.recursive => format!("{base}/**/{first}"),
        Some(first) => format!("{base}/{first}"),
        None => format!("{base}/*"),
    }
}

impl GameDetailView {
    pub(super) fn test_save_pattern(&mut self, cx: &mut Context<Self>) {
        let pattern = self
            .save_tester
            .pattern_input
            .read(cx)
            .value()
            .trim()
            .to_owned();
        if pattern.is_empty() {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    "Enter a path pattern to test first.",
                    ToastTone::Warning,
                    cx,
                )
            });
            return;
        }
        self.run_pattern_test(pattern, cx);
    }

    pub(super) fn run_pattern_test(&mut self, pattern: String, cx: &mut Context<Self>) {
        if self.save_tester.testing {
            return;
        }
        self.save_tester.testing = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move {
                backend
                    .test_config_path(
                        game_id,
                        ConfigPathRule {
                            path: pattern,
                            snapshot: false,
                        },
                    )
                    .await
            },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.save_tester.testing = false;
                    this.save_tester.result = Some(res.map_err(|e| e.message));
                    cx.notify();
                });
            },
        );
    }

    pub(super) fn load_save_suggestions(&mut self, cx: &mut Context<Self>) {
        if self.save_tester.suggesting {
            return;
        }
        self.save_tester.suggesting = true;
        cx.notify();
        let backend = self.state.read(cx).backend.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move {
                let saves = backend.suggest_save_paths(game_id).await;
                let rules = backend.suggest_rules(game_id).await;
                match (saves, rules) {
                    (Ok(saves), Ok(rules)) => Ok((saves, rules)),
                    (Err(err), _) | (_, Err(err)) => Err(err.message),
                }
            },
            move |res, cx| {
                entity.update(cx, |this, cx| {
                    this.save_tester.suggesting = false;
                    this.save_tester.suggestions = Some(res);
                    cx.notify();
                });
            },
        );
    }

    pub(super) fn apply_suggested_config_rule(
        &mut self,
        rule: ConfigPathRule,
        cx: &mut Context<Self>,
    ) {
        let Some(game) = self.game(cx) else {
            return;
        };
        let mut rules = game.config_paths.clone();
        if rules.iter().any(|r| r.path == rule.path) {
            self.state.update(cx, |s, cx| {
                s.push_toast("Config rule is already applied.", ToastTone::Info, cx)
            });
            return;
        }
        rules.push(rule);
        let backend = self.state.read(cx).backend.clone();
        let state = self.state.clone();
        let entity = cx.entity();
        let game_id = self.game_id;
        spawn_with_result(
            cx,
            async move { backend.set_config_paths(game_id, rules).await },
            move |res, cx| {
                state.update(cx, |s, cx| match res {
                    Ok(_) => {
                        s.push_toast("Config rule applied", ToastTone::Success, cx);
                        s.refresh_games(cx);
                    }
                    Err(err) => s.push_toast(
                        format!("Apply config rule failed: {}", err.message),
                        ToastTone::Error,
                        cx,
                    ),
                });
                entity.update(cx, |this, cx| this.reload_all(cx));
            },
        );
    }
}

fn result_box(
    view: &GameDetailView,
    theme: &gpui_kit::component::theme::Theme,
    fg: Hsla,
    muted: Hsla,
) -> impl IntoElement {
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(10.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.background);
    if view.save_tester.testing {
        return col.text_xs().text_color(muted).child("Testing pattern…");
    }
    match &view.save_tester.result {
        None => col
            .text_xs()
            .text_color(muted)
            .child("No test run yet. Enter a pattern and press Test pattern."),
        Some(Err(err)) => col.border_color(theme.colors.danger.opacity(0.45)).child(
            div()
                .text_xs()
                .text_color(theme.colors.danger)
                .child(format!("Test failed: {err}")),
        ),
        Some(Ok(test)) => {
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if test.matched_files.is_empty() {
                                theme.colors.warning
                            } else {
                                theme.colors.success
                            })
                            .child(if test.matched_files.is_empty() {
                                "No files matched this pattern right now.".to_owned()
                            } else {
                                format!(
                                    "Matched {} file(s) · {} total",
                                    test.matched_files.len(),
                                    format_bytes(test.total_bytes)
                                )
                            }),
                    )
                    .child(status_pill(
                        format!("{} matched", test.matched_files.len()),
                        theme.colors.info,
                    )),
            );
            for path in test.matched_files.iter().take(20) {
                col = col.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(lucide_icon("icons/file-text.svg", 12.0).text_color(muted))
                        .child(
                            div()
                                .text_xs()
                                .text_color(fg)
                                .child(path.to_string_lossy().into_owned()),
                        ),
                );
            }
            if test.matched_files.len() > 20 {
                col = col.child(div().text_xs().text_color(muted).child(format!(
                    "… and {} more file(s)",
                    test.matched_files.len() - 20
                )));
            }
            col
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn suggestion_row(
    idx: usize,
    kind_label: &'static str,
    kind_color: Hsla,
    template: &str,
    detail: String,
    test_pattern: Option<String>,
    apply_rule: Option<ConfigPathRule>,
    theme: &gpui_kit::component::theme::Theme,
    fg: Hsla,
    muted: Hsla,
    cx: &mut Context<GameDetailView>,
) -> Div {
    let mut row = div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(8.0))
        .p(px(8.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(theme.colors.border)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(status_pill(kind_label, kind_color))
                        .child(div().text_xs().text_color(fg).child(template.to_owned())),
                )
                .child(div().text_xs().text_color(muted).child(detail)),
        );
    let mut buttons = div().flex().items_center().gap(px(4.0)).flex_shrink_0();
    if let Some(pattern) = test_pattern {
        buttons = buttons.child(
            Button::new(("save-suggest-test", idx))
                .outline()
                .with_size(gpui_kit::component::Size::XSmall)
                .label("Test")
                .on_click(
                    cx.listener(move |this, _, _, cx| this.run_pattern_test(pattern.clone(), cx)),
                ),
        );
    }
    if let Some(rule) = apply_rule {
        buttons = buttons.child(
            Button::new(("save-suggest-apply", idx))
                .primary()
                .with_size(gpui_kit::component::Size::XSmall)
                .label("Apply config rule")
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_suggested_config_rule(rule.clone(), cx)
                })),
        );
    }
    if let Some(buttons) = Some(buttons) {
        row = row.child(buttons);
    }
    row
}

pub fn render_save_tester(
    view: &GameDetailView,
    game: &GameEntity,
    accent: Hsla,
    cx: &mut Context<GameDetailView>,
) -> Div {
    let theme = cx.theme().clone();
    let (fg, muted, border) = (
        theme.colors.foreground,
        theme.colors.muted_foreground,
        theme.colors.border,
    );
    let existing_rules = format!(
        "{} save rule(s) · {} config rule(s) on this game",
        game.save_paths.len(),
        game.config_paths.len()
    );
    let mut card = detail_card(theme.colors.secondary, border)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(lucide_icon("icons/file-text.svg", 15.0).text_color(accent))
                        .child(div().text_base().text_color(fg).child("Save Path Rule Tester")),
                )
                .child(status_pill(existing_rules, accent)),
        )
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child("Preview which files a save or config path pattern matches on this device before launching. Supports {InstallDir}, {StoreUserId}, %APPDATA% and * / ? wildcards; nothing is recorded."),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().child(Input::new(&view.save_tester.pattern_input).cleanable(false)))
                .child(
                    Button::new("save-tester-run")
                        .primary()
                        .small()
                        .loading(view.save_tester.testing)
                        .disabled(view.save_tester.testing)
                        .label("Test pattern")
                        .on_click(cx.listener(|this, _, _, cx| this.test_save_pattern(cx))),
                )
                .child(
                    Button::new("save-tester-suggest")
                        .outline()
                        .small()
                        .loading(view.save_tester.suggesting)
                        .disabled(view.save_tester.suggesting)
                        .label("Suggest paths")
                        .on_click(cx.listener(|this, _, _, cx| this.load_save_suggestions(cx))),
                ),
        )
        .child(result_box(view, &theme, fg, muted));

    if let Some(existing) = view.save_tester.suggestions.as_ref() {
        match existing {
            Err(err) => {
                card = card.child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.danger)
                        .child(format!("Suggestions failed: {err}")),
                );
            }
            Ok((saves, rules)) => {
                let mut suggestions = div().flex().flex_col().gap(px(6.0));
                let mut idx = 0usize;
                if let Some(source) = saves.source.as_ref() {
                    suggestions = suggestions.child(div().text_xs().text_color(muted).child(
                        format!("Wiki source: {} ({:?})", source.page, source.matched_by),
                    ));
                }
                if let Some(manifest) = saves.manifest.as_ref() {
                    suggestions =
                        suggestions.child(div().text_xs().text_color(muted).child(format!(
                            "Manifest entry: {} ({:?})",
                            manifest.title, manifest.matched_by
                        )));
                }
                for rule in &saves.rules {
                    idx += 1;
                    let test_pattern = rule.rule.as_ref().map(save_rule_pattern);
                    let detail = match (rule.resolved_path.as_ref(), rule.skipped.as_ref()) {
                        (_, Some(skip)) => format!("skipped: {skip}"),
                        (Some(path), None) => format!(
                            "resolves to {} · {}",
                            path.to_string_lossy(),
                            if rule.exists {
                                "exists here"
                            } else {
                                "not present"
                            }
                        ),
                        (None, None) => "no resolved path on this device".to_owned(),
                    };
                    let kind_label = match rule.kind {
                        SuggestedKind::Save => "Save",
                        SuggestedKind::Config => "Config",
                    };
                    suggestions = suggestions.child(suggestion_row(
                        idx,
                        kind_label,
                        theme.colors.info,
                        &rule.template,
                        detail,
                        test_pattern,
                        None,
                        &theme,
                        fg,
                        muted,
                        cx,
                    ));
                }
                for (n, RuleSuggestion { rule, reason }) in rules.save_paths.iter().enumerate() {
                    idx += 1;
                    let test_pattern = Some(save_rule_pattern(rule));
                    suggestions = suggestions.child(suggestion_row(
                        idx + n,
                        "Save rule",
                        theme.colors.info,
                        &rule.path,
                        reason.clone(),
                        test_pattern,
                        None,
                        &theme,
                        fg,
                        muted,
                        cx,
                    ));
                }
                let offset = idx + rules.save_paths.len();
                for (n, RuleSuggestion { rule, reason }) in rules.config_paths.iter().enumerate() {
                    let test_pattern = Some(rule.path.clone());
                    suggestions = suggestions.child(suggestion_row(
                        offset + n + 1,
                        "Config",
                        theme.colors.success,
                        &rule.path,
                        reason.clone(),
                        test_pattern,
                        Some(rule.clone()),
                        &theme,
                        fg,
                        muted,
                        cx,
                    ));
                }
                if saves.rules.is_empty()
                    && rules.config_paths.is_empty()
                    && rules.save_paths.is_empty()
                {
                    suggestions = suggestions.child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("No suggestions returned for this game."),
                    );
                }
                card = card.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Provider suggestions (never applied automatically)"),
                        )
                        .child(suggestions),
                );
            }
        }
    }
    card
}
