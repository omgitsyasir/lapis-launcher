//! Local "Now playing" activity feed card on the Discord settings page (no network/P2P).

use chrono::Utc;
use gpui::{Context, Div, ParentElement};
use gpui_kit::component::theme::Theme;

use super::{SettingsView, card_title, settings_card};
use crate::widgets::activity_feed::render_local_activity_feed;

/// Renders the local-only activity feed card built from `state.games`.
pub(super) fn render_activity_card(
    view: &SettingsView,
    theme: &Theme,
    cx: &mut Context<SettingsView>,
) -> Div {
    let (games, media_root) = {
        let state = view.state.read(cx);
        (state.games.clone(), state.backend.media_root())
    };
    let feed = render_local_activity_feed(
        &games,
        theme,
        Utc::now(),
        6,
        &view.state,
        media_root.as_deref(),
        &std::collections::HashMap::new(),
    );
    settings_card(theme)
        .child(card_title(
            "Local “Now playing” Activity Feed",
            Some(
                "Local-only: built from your library records on this device (running state, playtime ledger, session count, last played). Nothing here is sent to Discord, synced, or fetched from the network/P2P. Click a row to open the game.",
            ),
            theme,
        ))
        .child(feed)
}
