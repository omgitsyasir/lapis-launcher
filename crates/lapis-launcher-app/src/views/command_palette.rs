//! `Ctrl+K` command palette overlay powered by gpui-kit `Command`: games, recents,
//! install/launch, routes, settings, and actions.

use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use gpui_kit::component::{
    ActiveTheme, Icon,
    command::{Command, CommandGroup, CommandItem, CommandState},
};

use crate::routes::Route;
use crate::state::LauncherState;
use crate::theme::LapisThemePreset;
use crate::views::library::launch_or_stop_game;
use crate::views::palette_model::{PaletteCommand, PaletteGame, build_groups};

/// Renders the centered command palette modal overlay when open.
pub fn render_command_palette(
    state_entity: &Entity<LauncherState>,
    command_state: &Entity<CommandState>,
    cx: &mut Context<super::shell::ShellView>,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let state = state_entity.read(cx);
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
    // Build the full model; Command handles query filtering and highlighting locally.
    let groups = build_groups("", &games, state.theme_preset, steamless_target);
    let commands: Vec<Vec<PaletteCommand>> = groups
        .iter()
        .map(|group| group.entries.iter().map(|entry| entry.command).collect())
        .collect();
    let mut command_groups = Vec::with_capacity(groups.len());
    for group in groups {
        let mut cmd_group = CommandGroup::new().label(group.title);
        for entry in group.entries {
            cmd_group = cmd_group.item(
                CommandItem::new()
                    .label(entry.label)
                    .keywords([entry.tag])
                    .icon(Icon::new(entry.icon)),
            );
        }
        command_groups.push(cmd_group);
    }

    let confirm_entity = state_entity.clone();
    let confirm_games = games.clone();
    let cancel_entity = state_entity.clone();
    let mut command = Command::new(command_state)
        .placeholder("Search games & actions…")
        .highlight_matches(true)
        .bordered(false)
        .max_h(px(400.0));
    for group in command_groups {
        command = command.group(group);
    }
    command = command
        .on_confirm(move |index, window, cx| {
            let Some(command) = commands
                .get(index.section)
                .and_then(|group| group.get(index.row))
                .copied()
            else {
                return;
            };
            let launch_title = match command {
                PaletteCommand::LaunchGame(id, _) => confirm_games
                    .iter()
                    .find(|g| g.id == id)
                    .map(|g| g.title.clone())
                    .unwrap_or_default(),
                _ => String::new(),
            };
            handle_command(&confirm_entity, command, &launch_title, window, cx);
        })
        .on_cancel(move |_, cx| {
            cancel_entity.update(cx, |s, cx| s.close_command_palette(cx));
        });

    let backdrop_entity = state_entity.clone();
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
                .w(px(600.0))
                .max_h(px(520.0))
                .flex()
                .flex_col()
                .overflow_hidden()
                .rounded(px(12.0))
                .border_1()
                .border_color(theme.colors.border)
                .bg(theme.colors.popover)
                .shadow_lg()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(command),
        )
}

fn handle_command(
    entity: &Entity<LauncherState>,
    command: PaletteCommand,
    launch_title: &str,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) {
    match command {
        PaletteCommand::OpenGame(id) => {
            entity.update(cx, |s, cx| s.navigate(Route::GameDetail(id), cx));
        }
        PaletteCommand::LaunchGame(id, running) => {
            let title = launch_title.to_owned();
            entity.update(cx, |s, cx| s.close_command_palette(cx));
            launch_or_stop_game(entity.clone(), id, title, running, window, cx);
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
