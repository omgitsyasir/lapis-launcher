//! `Ctrl+K` command palette overlay: games, recents, install/launch, routes, settings, actions.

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

use crate::routes::Route;
use crate::state::LauncherState;
use crate::theme::LapisThemePreset;
use crate::views::library::launch_or_stop_game;
use crate::views::palette_model::{PaletteCommand, PaletteGame, build_groups};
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

    let games: Vec<PaletteGame> = state
        .games
        .iter()
        .map(|g| PaletteGame {
            id: g.id,
            title: g.title.clone(),
            installed: matches!(
                g.state,
                lapis_domain::GameState::Installed
                    | lapis_domain::GameState::Running
                    | lapis_domain::GameState::Suspended
            ),
            running: g.state.is_running(),
            last_played: lapis_domain::EffectiveDetails::of(g).last_played,
        })
        .collect();
    let steamless_target = state
        .library_selection
        .iter()
        .find_map(|id| {
            games
                .iter()
                .find(|g| g.id == *id && g.installed)
                .map(|g| (g.id, g.title.clone()))
        })
        .or_else(|| {
            games
                .iter()
                .find(|g| g.installed)
                .map(|g| (g.id, g.title.clone()))
        });
    let groups = build_groups(&query, &games, state.theme_preset, steamless_target);

    let mut list = div().flex().flex_col().gap(px(2.0));
    if groups.is_empty() {
        list = list.child(
            div()
                .px(px(10.0))
                .py(px(18.0))
                .text_xs()
                .text_color(theme.colors.muted_foreground)
                .child("No matching games, routes, or actions."),
        );
    }
    for (group_idx, group) in groups.into_iter().enumerate() {
        list = list.child(section_label(group.title, &theme));
        for (entry_idx, entry) in group.entries.into_iter().enumerate() {
            let entity = state_entity.clone();
            let command = entry.command;
            let launch_title = match command {
                PaletteCommand::LaunchGame(id, _) => games
                    .iter()
                    .find(|g| g.id == id)
                    .map(|g| g.title.clone())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            list = list.child(palette_row(
                ("pal-entry", group_idx * 1000 + entry_idx),
                entry.icon,
                entry.label,
                entry.tag,
                &theme,
                move |_, _, cx| {
                    handle_command(&entity, command, &launch_title, cx);
                },
            ));
        }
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
                .w(px(580.0))
                .max_h(px(500.0))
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
                                .tooltip("Close command palette")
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

fn handle_command(
    entity: &Entity<LauncherState>,
    command: PaletteCommand,
    launch_title: &str,
    cx: &mut gpui::App,
) {
    match command {
        PaletteCommand::OpenGame(id) => {
            entity.update(cx, |s, cx| s.navigate(Route::GameDetail(id), cx));
        }
        PaletteCommand::LaunchGame(id, running) => {
            let title = launch_title.to_owned();
            entity.update(cx, |s, cx| s.close_command_palette(cx));
            launch_or_stop_game(entity.clone(), id, title, running, cx);
        }
        PaletteCommand::InstallGame(id) => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.open_install_wizard(id, false, cx);
            });
        }
        PaletteCommand::Navigate(route) => {
            entity.update(cx, |s, cx| s.navigate(route, cx));
        }
        PaletteCommand::OpenSettings(section) => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.navigate(Route::Settings(section), cx);
            });
        }
        PaletteCommand::SyncNow => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.trigger_sync_now(cx);
            });
        }
        PaletteCommand::OpenDrawer(tab) => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.set_drawer_tab(tab, cx);
            });
        }
        PaletteCommand::RefreshLibrary => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.refresh_all(cx);
                s.push_toast("Refreshing library…", crate::state::ToastTone::Info, cx);
            });
        }
        PaletteCommand::RunSteamless(id) => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.run_steamless_on(id, cx);
            });
        }
        PaletteCommand::ApplyTheme(preset) => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.apply_theme(preset, cx);
            });
        }
        PaletteCommand::CycleTheme => {
            let current = entity.read(cx).theme_preset;
            let next = next_theme(current);
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.apply_theme(next, cx);
            });
        }
        PaletteCommand::ToggleHighContrast => {
            let next = !entity.read(cx).high_contrast;
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.set_high_contrast(next, cx);
            });
        }
        PaletteCommand::ToggleReduceMotion => {
            let next = !entity.read(cx).reduce_motion;
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.set_reduce_motion(next, cx);
            });
        }
        PaletteCommand::OpenOnboarding => {
            entity.update(cx, |s, cx| {
                s.close_command_palette(cx);
                s.open_onboarding(cx);
            });
        }
    }
}

fn next_theme(current: LapisThemePreset) -> LapisThemePreset {
    let all = LapisThemePreset::ALL;
    let idx = all.iter().position(|p| *p == current).unwrap_or(0);
    all[(idx + 1) % all.len()]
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
        .active(|s| s.opacity(0.82))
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
