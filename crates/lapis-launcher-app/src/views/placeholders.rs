//! Clean temporary route panels for Phase 3/4 views powered by live `LauncherState` data.

use chrono::Utc;
use gpui::{
    Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use lapis_domain::GameState;
use uuid::Uuid;

use crate::state::{LauncherState, Route, SettingsSection};
use crate::theme::LapisThemePreset;
use crate::widgets::{LapisIcon, format_bytes, format_playtime, format_relative, status_pill};

/// Renders the active route's temporary Phase 2 view displaying real backend counts.
pub fn render_route(state_entity: &Entity<LauncherState>, cx: &mut gpui::App) -> gpui::AnyElement {
    let theme = cx.theme().clone();
    let state = state_entity.read(cx);
    let content = match state.route {
        Route::Home => render_library(state, state_entity, &theme, false),
        Route::Library => render_library(state, state_entity, &theme, false),
        Route::Installed => render_library(state, state_entity, &theme, true),
        Route::Search => render_discover(state, &theme),
        Route::GameDetail(id) => render_game_detail(state, state_entity, id, &theme),
        Route::Saves => render_saves(state, &theme),
        Route::Stats => render_stats(state, &theme),
        Route::Extensions => render_extensions(state, &theme),
        Route::Settings(section) => render_settings(state, state_entity, section, &theme),
    };
    gpui::IntoElement::into_any_element(
        div()
            .id("viewport-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scrollbar()
            .p(px(24.0))
            .child(content),
    )
}

fn render_library(
    state: &LauncherState,
    entity: &Entity<LauncherState>,
    theme: &gpui_kit::component::theme::Theme,
    installed_only: bool,
) -> gpui::AnyElement {
    let games: Vec<_> = state
        .games
        .iter()
        .filter(|g| {
            !installed_only
                || matches!(
                    g.state,
                    GameState::Installed | GameState::Running | GameState::Suspended
                )
        })
        .collect();
    let heading = if installed_only {
        "Installed Games"
    } else {
        "Game Library"
    };

    let mut header = div()
        .flex()
        .items_center()
        .justify_between()
        .mb(px(16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(page_title(heading, theme))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.colors.muted_foreground)
                        .child(format!(
                            "{} games • {} installed • {} active transfers",
                            state.games.len(),
                            state.installed_game_count(),
                            state.active_transfer_count()
                        )),
                ),
        );
    if !state.conflicts.is_empty() {
        header = header.child(status_pill(
            format!("{} sync conflict(s)", state.conflicts.len()),
            theme.colors.warning,
        ));
    }

    if games.is_empty() {
        return gpui::IntoElement::into_any_element(div().flex().flex_col().child(header).child(
            empty_card(
                LapisIcon::Cartridge,
                "No games here yet",
                "Use Discover or connect a remote server in Settings to populate your library.",
                theme,
            ),
        ));
    }

    let mut grid = div().flex().flex_wrap().gap(px(16.0));
    for game in games {
        let game_id = game.id;
        let nav_entity = entity.clone();
        let (label, color) = match game.state {
            GameState::Installed => ("Installed", theme.colors.success),
            GameState::Running => ("Running", theme.colors.primary),
            GameState::Suspended => ("Suspended", theme.colors.warning),
            GameState::Available => ("Available", theme.colors.info),
            GameState::Catalog => ("Catalog", theme.colors.muted_foreground),
            _ => ("Unknown", theme.colors.muted_foreground),
        };
        let size_text = game
            .install_size_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "Cloud".to_string());
        let playtime_text = format_playtime(game.playtime.total_seconds());

        grid = grid.child(
            div()
                .id((
                    "game-card",
                    game_id.as_u64_pair().0 ^ game_id.as_u64_pair().1.rotate_left(17),
                ))
                .w(px(236.0))
                .p(px(16.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .cursor_pointer()
                .hover(|s| s.border_color(theme.colors.primary.opacity(0.65)))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            Icon::new(LapisIcon::Gamepad)
                                .with_size(px(20.0))
                                .text_color(theme.colors.primary),
                        )
                        .child(status_pill(label, color)),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_base()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme.colors.foreground)
                        .child(game.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(playtime_text)
                        .child(size_text),
                )
                .on_click(move |_, _, cx| {
                    nav_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
                }),
        );
    }

    gpui::IntoElement::into_any_element(div().flex().flex_col().child(header).child(grid))
}

fn render_discover(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(page_title("Discover", theme))
            .child(empty_card(
                LapisIcon::ArcadeCompass,
                "Catalog search ready",
                format!(
                    "{} games currently indexed in library. Full Discover view arrives in Phase 3.",
                    state.games.len()
                ),
                theme,
            )),
    )
}

fn render_game_detail(
    state: &LauncherState,
    entity: &Entity<LauncherState>,
    id: Uuid,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    let Some(game) = state.games.iter().find(|g| g.id == id) else {
        return gpui::IntoElement::into_any_element(empty_card(
            LapisIcon::Gamepad,
            "Game not found",
            "This title is no longer present in the library.",
            theme,
        ));
    };
    let back_entity = entity.clone();
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(page_title(game.title.clone(), theme))
                    .child(
                        Button::new("detail-back")
                            .ghost()
                            .with_size(Size::Small)
                            .label("Back to Library")
                            .on_click(move |_, _, cx| {
                                back_entity.update(cx, |s, cx| s.navigate(Route::Library, cx));
                            }),
                    ),
            )
            .child(
                div()
                    .p(px(16.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.muted)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .text_sm()
                    .text_color(theme.colors.muted_foreground)
                    .child(format!("State: {:?}", game.state))
                    .child(format!(
                        "Playtime: {}",
                        format_playtime(game.playtime.total_seconds())
                    ))
                    .child(format!(
                        "Install size: {}",
                        game.install_size_bytes
                            .map(format_bytes)
                            .unwrap_or_else(|| "Not installed".to_string())
                    )),
            ),
    )
}

fn render_saves(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    let now = Utc::now();
    let mut rows = div().flex().flex_col().gap(px(8.0));
    for entry in &state.saves {
        rows = rows.child(
            div()
                .p(px(12.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.muted)
                .flex()
                .items_center()
                .justify_between()
                .text_sm()
                .child(entry.label.clone().unwrap_or_else(|| entry.save_id.clone()))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .child(format_relative(entry.saved_at, now)),
                ),
        );
    }
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(page_title(
                format!(
                    "Cloud Saves ({} snapshots, {} conflicts)",
                    state.saves.len(),
                    state.conflicts.len()
                ),
                theme,
            ))
            .child(rows),
    )
}

fn render_stats(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    let total_secs: u64 = state.games.iter().map(|g| g.playtime.total_seconds()).sum();
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(page_title("Stats & Playtime", theme))
            .child(empty_card(
                LapisIcon::Leaderboard,
                format!("{} total playtime", format_playtime(total_secs)),
                format!(
                    "Tracked across {} titles. Rich charts arrive in Phase 4.",
                    state.games.len()
                ),
                theme,
            )),
    )
}

fn render_extensions(
    state: &LauncherState,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    let count = state
        .extensions
        .as_ref()
        .map(|e| e.extensions.len())
        .unwrap_or(0);
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(page_title(format!("Extensions ({count} installed)"), theme))
            .child(empty_card(
                LapisIcon::ModChip,
                "Extension ecosystem connected",
                format!(
                    "{} remote(s) configured. Full management UI arrives in Phase 4.",
                    state.remotes.len()
                ),
                theme,
            )),
    )
}

fn render_settings(
    state: &LauncherState,
    entity: &Entity<LauncherState>,
    section: SettingsSection,
    theme: &gpui_kit::component::theme::Theme,
) -> gpui::AnyElement {
    let mut presets = div().flex().flex_wrap().gap(px(8.0));
    for (idx, preset) in LapisThemePreset::ALL.iter().enumerate() {
        let p = *preset;
        let active = state.theme_preset == p;
        let e = entity.clone();
        presets = presets.child(
            Button::new(("theme-preset", idx))
                .with_size(Size::Small)
                .when(active, |b| b.primary())
                .when(!active, |b| b.secondary())
                .label(p.label())
                .on_click(move |_, _, cx| {
                    e.update(cx, |s, cx| s.apply_theme(p, cx));
                }),
        );
    }
    gpui::IntoElement::into_any_element(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(page_title(format!("Settings · {}", section.label()), theme))
            .child(
                div()
                    .p(px(16.0))
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.muted)
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.colors.foreground)
                            .child("Theme Preset"),
                    )
                    .child(presets),
            ),
    )
}

fn page_title(
    title: impl Into<gpui::SharedString>,
    theme: &gpui_kit::component::theme::Theme,
) -> impl IntoElement {
    div()
        .text_xl()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(theme.colors.foreground)
        .child(title.into())
}

fn empty_card(
    icon: LapisIcon,
    title: impl Into<gpui::SharedString>,
    body: impl Into<gpui::SharedString>,
    theme: &gpui_kit::component::theme::Theme,
) -> impl IntoElement {
    div()
        .p(px(24.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.muted)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            Icon::new(icon)
                .with_size(px(24.0))
                .text_color(theme.colors.primary),
        )
        .child(
            div()
                .text_base()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme.colors.foreground)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.colors.muted_foreground)
                .child(body.into()),
        )
}
