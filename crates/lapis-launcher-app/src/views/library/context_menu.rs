//! Reusable right-click context menu for library game cards.

use std::path::PathBuf;

use gpui::{Entity, InteractiveElement, IntoElement, ParentElement, Styled};
use gpui_kit::component::{
    Icon, IconName,
    menu::{ContextMenuExt, PopupMenu, PopupMenuItem},
};
use lapis_domain::GameState;
use uuid::Uuid;

use super::filter::is_installed_state;
use super::ops;
use crate::state::LauncherState;
use crate::widgets::lucide;

/// Snapshot of everything the game context menu needs to build its actions.
#[derive(Clone)]
pub(crate) struct GameMenu {
    pub game_id: Uuid,
    pub title: String,
    pub state: GameState,
    pub is_favorite: bool,
    pub is_hidden: bool,
    pub pinned: bool,
    pub install_dir: Option<PathBuf>,
    pub has_source: bool,
    pub state_entity: Entity<LauncherState>,
}

/// Attaches the shared right-click (and Shift+F10) game menu to `element`.
pub(crate) fn attach_game_menu<E>(element: E, game_menu: GameMenu) -> impl IntoElement
where
    E: InteractiveElement + ParentElement + Styled + IntoElement + 'static,
{
    element.context_menu(move |menu, _window, _cx| build_menu(menu, &game_menu))
}

fn build_menu(mut menu: PopupMenu, ctx: &GameMenu) -> PopupMenu {
    let id = ctx.game_id;
    let title = ctx.title.clone();
    let is_installed = is_installed_state(ctx.state);
    let is_running = ctx.state.is_running();
    let state = ctx.state_entity.clone();

    let primary_label = if is_running {
        "Stop"
    } else if is_installed {
        "Play"
    } else {
        "Open details"
    };
    let primary_icon: Icon = if is_running {
        IconName::Square.into()
    } else if is_installed {
        IconName::Play.into()
    } else {
        IconName::Info.into()
    };
    menu = menu.item(
        PopupMenuItem::new(primary_label)
            .icon(primary_icon)
            .on_click(move |_, window, cx| {
                ops::primary_action(&state, id, &title, is_installed, is_running, window, cx);
            }),
    );

    if is_installed {
        let open_state = ctx.state_entity.clone();
        menu = menu.item(
            PopupMenuItem::new("Open details")
                .icon(IconName::ExternalLink)
                .on_click(move |_, _, cx| {
                    open_state.update(cx, |s, cx| {
                        s.navigate(crate::routes::Route::GameDetail(id), cx)
                    });
                }),
        );
    }

    if !is_installed && ctx.has_source {
        let install_state = ctx.state_entity.clone();
        menu = menu.item(
            PopupMenuItem::new("Install")
                .icon(lucide("icons/download.svg"))
                .on_click(move |_, _, cx| {
                    ops::open_install_wizard(&install_state, id, cx);
                }),
        );
    }

    menu = menu.item(PopupMenuItem::separator());

    let fav = ctx.is_favorite;
    let fav_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new(if fav {
            "Remove from favorites"
        } else {
            "Add to favorites"
        })
        .icon(IconName::Star)
        .checked(fav)
        .on_click(move |_, _, cx| {
            ops::set_favorite_many(&fav_state, vec![id], !fav, cx);
        }),
    );

    let pinned = ctx.pinned;
    let pin_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new(if pinned { "Unpin" } else { "Pin to top" })
            .icon(lucide("icons/pin.svg"))
            .checked(pinned)
            .on_click(move |_, _, cx| {
                pin_state.update(cx, |s, cx| s.toggle_pin(id, cx));
            }),
    );

    let hidden = ctx.is_hidden;
    let hide_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new(if hidden { "Unhide game" } else { "Hide game" })
            .icon(if hidden {
                IconName::Eye
            } else {
                IconName::EyeOff
            })
            .checked(hidden)
            .on_click(move |_, _, cx| {
                ops::set_hidden_many(&hide_state, vec![id], !hidden, cx);
            }),
    );

    menu = menu.item(PopupMenuItem::separator());

    let refresh_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new("Refresh metadata")
            .icon(IconName::RefreshCw)
            .on_click(move |_, _, cx| {
                ops::refresh_metadata_many(&refresh_state, vec![id], cx);
            }),
    );

    let folder_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new("Open install folder")
            .icon(IconName::FolderOpen)
            .disabled(ctx.install_dir.is_none())
            .on_click(move |_, _, cx| {
                ops::open_install_folder(&folder_state, id, cx);
            }),
    );

    let copy_state = ctx.state_entity.clone();
    menu = menu.item(
        PopupMenuItem::new("Copy game ID")
            .icon(IconName::Copy)
            .on_click(move |_, _, cx| {
                ops::copy_game_id(&copy_state, id, cx);
            }),
    );

    if is_installed {
        let uninstall_state = ctx.state_entity.clone();
        menu = menu.item(PopupMenuItem::separator()).item(
            PopupMenuItem::new("Uninstall")
                .icon(lucide("icons/trash.svg"))
                .danger()
                .on_click(move |_, _, cx| {
                    ops::uninstall_many(&uninstall_state, vec![id], cx);
                }),
        );
    }

    menu
}
