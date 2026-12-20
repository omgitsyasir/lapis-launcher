//! `Ctrl+K` command palette overlay filtering games, navigation routes, and quick actions.

use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, Size,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    scroll::ScrollableElement,
};

use crate::state::{DrawerTab, LauncherState, Route, SettingsSection};
use crate::theme::LapisThemePreset;
use crate::widgets::LapisIcon;

/// Renders the centered command palette modal overlay when open.
pub fn render_command_palette(
    state_entity: &Entity<LauncherState>,
    input_state: &Entity<InputState>,
    cx: &mut Context<super::shell::ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let state = state_entity.read(cx);
    let query = state.search_query.trim().to_lowercase();

    let routes: &[(Route, &str, LapisIcon)] = &[
        (Route::Home, "Go to Home", LapisIcon::ArcadeCompass),
        (Route::Library, "Go to Library", LapisIcon::Cartridge),
        (Route::Installed, "Go to Installed", LapisIcon::Gamepad),
        (Route::Search, "Go to Discover", LapisIcon::ArcadeCompass),
        (Route::Saves, "Go to Cloud Saves", LapisIcon::MemoryCard),
        (
            Route::Stats,
            "Go to Stats & Playtime",
            LapisIcon::Leaderboard,
        ),
        (Route::Extensions, "Go to Extensions", LapisIcon::ModChip),
        (
            Route::Settings(SettingsSection::ServerSync),
            "Settings: Server & Sync",
            LapisIcon::ServerNode,
        ),
        (
            Route::Settings(SettingsSection::Appearance),
            "Settings: Appearance",
            LapisIcon::LapisMono,
        ),
    ];

    let matching_games: Vec<_> = state
        .games
        .iter()
        .filter(|g| query.is_empty() || g.title.to_lowercase().contains(&query))
        .take(6)
        .map(|g| (g.id, g.title.clone()))
        .collect();

    let matching_routes: Vec<_> = routes
        .iter()
        .filter(|(_, label, _)| query.is_empty() || label.to_lowercase().contains(&query))
        .copied()
        .collect();

    let mut list = div().flex().flex_col().gap(px(2.0));

    if !matching_games.is_empty() {
        list = list.child(section_label("GAMES", &theme));
        for (id, title) in matching_games {
            let entity = state_entity.clone();
            list = list.child(palette_row(
                (
                    "pal-game",
                    id.as_u64_pair().0 ^ id.as_u64_pair().1.rotate_left(17),
                ),
                LapisIcon::Gamepad,
                title,
                "Open",
                &theme,
                move |_, _, cx| {
                    entity.update(cx, |s, cx| s.navigate(Route::GameDetail(id), cx));
                },
            ));
        }
    }

    if !matching_routes.is_empty() {
        list = list.child(section_label("NAVIGATION", &theme));
        for (idx, (route, label, icon)) in matching_routes.into_iter().enumerate() {
            let entity = state_entity.clone();
            list = list.child(palette_row(
                ("pal-route", idx),
                icon,
                label,
                "Route",
                &theme,
                move |_, _, cx| {
                    entity.update(cx, |s, cx| s.navigate(route, cx));
                },
            ));
        }
    }

    if query.is_empty() || "sync now".contains(&query) {
        list = list.child(section_label("QUICK ACTIONS", &theme));
        let sync_entity = state_entity.clone();
        list = list.child(palette_row(
            "pal-action-sync",
            LapisIcon::CloudSync,
            "Sync Now",
            "Action",
            &theme,
            move |_, _, cx| {
                sync_entity.update(cx, |s, cx| {
                    s.close_command_palette(cx);
                    s.trigger_sync_now(cx);
                });
            },
        ));
        let drawer_entity = state_entity.clone();
        list = list.child(palette_row(
            "pal-action-transfers",
            LapisIcon::DownloadBolt,
            "Open Transfers Drawer",
            "Action",
            &theme,
            move |_, _, cx| {
                drawer_entity.update(cx, |s, cx| {
                    s.close_command_palette(cx);
                    s.set_drawer_tab(DrawerTab::Transfers, cx);
                });
            },
        ));
    }

    for (idx, preset) in LapisThemePreset::ALL.iter().copied().enumerate() {
        let label = format!("Theme: {}", preset.label());
        if !query.is_empty() && !label.to_lowercase().contains(&query) {
            continue;
        }
        let entity = state_entity.clone();
        list = list.child(palette_row(
            ("pal-theme", idx),
            LapisIcon::LapisMono,
            label,
            "Theme",
            &theme,
            move |_, _, cx| {
                entity.update(cx, |s, cx| {
                    s.close_command_palette(cx);
                    s.apply_theme(preset, cx);
                });
            },
        ));
    }

    let backdrop_entity = state_entity.clone();
    let close_entity = state_entity.clone();

    div()
        .id("command-palette-backdrop")
        .absolute()
        .inset_0()
        .flex()
        .items_start()
        .justify_center()
        .pt(px(88.0))
        .bg(theme.colors.overlay.opacity(0.62))
        .on_click(move |_, _, cx| {
            backdrop_entity.update(cx, |s, cx| s.close_command_palette(cx));
        })
        .child(
            div()
                .id("command-palette-card")
                .w(px(560.0))
                .max_h(px(460.0))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(12.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.popover)
                .shadow_lg()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .p(px(12.0))
                        .border_b_1()
                        .border_color(theme.colors.border)
                        .child(
                            Icon::new(LapisIcon::ArcadeCompass)
                                .with_size(px(16.0))
                                .text_color(theme.colors.primary),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(input_state).appearance(false)),
                        )
                        .child(
                            Button::new("pal-close")
                                .ghost()
                                .with_size(Size::XSmall)
                                .label("Esc")
                                .on_click(move |_, _, cx| {
                                    close_entity.update(cx, |s, cx| s.close_command_palette(cx));
                                }),
                        ),
                )
                .child(
                    div()
                        .id("command-palette-list")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .p(px(8.0))
                        .child(list),
                ),
        )
}

fn section_label(
    text: &'static str,
    theme: &gpui_kit::component::theme::Theme,
) -> impl IntoElement {
    div()
        .px(px(8.0))
        .pt(px(8.0))
        .pb(px(4.0))
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme.colors.muted_foreground)
        .child(text)
}

fn palette_row(
    id: impl Into<gpui::ElementId>,
    icon: LapisIcon,
    label: impl Into<gpui::SharedString>,
    tag: &'static str,
    theme: &gpui_kit::component::theme::Theme,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .hover(|s| s.bg(theme.colors.accent))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .min_w_0()
                .child(
                    Icon::new(icon)
                        .with_size(px(15.0))
                        .text_color(theme.colors.muted_foreground),
                )
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .text_sm()
                        .text_color(theme.colors.foreground)
                        .child(label.into()),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child(tag),
        )
        .on_click(on_click)
}
