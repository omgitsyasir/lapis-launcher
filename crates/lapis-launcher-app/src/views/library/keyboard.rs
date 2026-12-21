//! Keyboard cursor navigation and shortcuts for the Library grid/list/banners.

use gpui::{App, Context, Focusable as _, Window};
use uuid::Uuid;

use super::LibraryView;
use crate::routes::{Route, ToastTone};
use crate::views::library::launch_or_stop_game;

impl LibraryView {
    /// Focus handle of the library root (keyboard context owner).
    pub fn library_focus_handle(&self) -> gpui::FocusHandle {
        self.focus_handle.clone()
    }

    /// Focuses the library search input (Ctrl+F).
    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// Whether any text input owned by this view currently holds keyboard focus.
    pub(super) fn input_focused(&self, window: &Window, cx: &App) -> bool {
        let Some(focused) = window.focused(cx) else {
            return false;
        };
        let handles = [
            self.search_input.read(cx).focus_handle(cx),
            self.save_input.read(cx).focus_handle(cx),
            self.tag_input.read(cx).focus_handle(cx),
        ];
        handles.contains(&focused)
    }

    /// True when library shortcuts may safely act (no modal/overlay open, root focused,
    /// or focus is still on a non-input descendant).
    pub(super) fn shortcuts_allowed(&self, window: &Window, cx: &App) -> bool {
        let state = self.state.read(cx);
        if state.command_palette_open
            || state.add_game_open
            || state.install_wizard.is_some()
            || (!state.onboarding_complete || state.onboarding_open)
            || state.toast_center_open
        {
            return false;
        }
        !self.input_focused(window, cx)
    }

    /// Clamps the keyboard cursor against the currently visible filtered list.
    pub(super) fn sync_cursor(&mut self) {
        if let Some(cursor) = self.cursor
            && !self.visible_ids.contains(&cursor)
        {
            self.cursor = self.visible_ids.first().copied();
        }
    }

    /// Moves the keyboard cursor by grid cell deltas.
    pub(super) fn nav_move(&mut self, dx: i32, dy: i32, cx: &mut Context<Self>) {
        if self.visible_ids.is_empty() {
            return;
        }
        let len = self.visible_ids.len();
        let cols = self.columns.max(1) as i32;
        let cur = self
            .cursor
            .and_then(|id| self.visible_ids.iter().position(|v| *v == id))
            .map(|i| i as i32);
        let next = match cur {
            None => 0,
            Some(i) => (i + dx + dy * cols).clamp(0, len as i32 - 1),
        };
        let id = self.visible_ids[next as usize];
        self.cursor = Some(id);
        cx.notify();
    }

    pub(super) fn handle_nav(&mut self, dx: i32, dy: i32, window: &Window, cx: &mut Context<Self>) {
        if self.shortcuts_allowed(window, cx) {
            self.nav_move(dx, dy, cx);
        }
    }

    pub(super) fn open_cursor(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.shortcuts_allowed(window, cx) {
            return;
        }
        if let Some(id) = self.cursor {
            self.state
                .update(cx, |s, cx| s.navigate(Route::GameDetail(id), cx));
        }
    }

    pub(super) fn toggle_play_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shortcuts_allowed(window, cx) {
            return;
        }
        let Some(id) = self.cursor else {
            return;
        };
        let Some(game) = self
            .state
            .read(cx)
            .games
            .iter()
            .find(|g| g.id == id)
            .cloned()
        else {
            return;
        };
        let running = game.state.is_running();
        let installed = matches!(
            game.state,
            lapis_domain::GameState::Installed
                | lapis_domain::GameState::Running
                | lapis_domain::GameState::Suspended
        );
        if !running && !installed {
            self.state.update(cx, |s, cx| {
                s.push_toast(
                    format!(
                        "{} is not installed yet — press Enter for details.",
                        game.title
                    ),
                    ToastTone::Info,
                    cx,
                );
            });
            return;
        }
        let entity = self.state.clone();
        launch_or_stop_game(entity, id, game.title.clone(), running, window, cx);
    }

    pub(super) fn toggle_favorite_cursor(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.shortcuts_allowed(window, cx) {
            return;
        }
        let target: Option<Uuid> = self.cursor.or_else(|| {
            let selection = &self.state.read(cx).library_selection;
            if selection.len() == 1 {
                selection.iter().next().copied()
            } else {
                None
            }
        });
        if let Some(id) = target {
            self.state.update(cx, |s, cx| s.toggle_favorite(id, cx));
        }
    }
}
