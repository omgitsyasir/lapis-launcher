//! Local-only "Now playing" / recent activity feed built from `state.games` (no network/P2P).

use std::collections::HashMap;
use std::path::Path;

use chrono::{DateTime, Utc};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Div, Entity, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, StyledImage, div, hsla, px,
};
use gpui_kit::component::{StyledExt, theme::Theme};
use lapis_domain::{ArtworkKind, EffectiveDetails, GameEntity};

use crate::image_cache::CachedImage;
use crate::routes::Route;
use crate::state::LauncherState;
use crate::views::artwork;
use crate::views::library::filter::{cover_hue, game_monogram};
use crate::widgets::format::{format_playtime, format_relative};

/// A game's small square icon for a feed row: its artwork when there is one, else a
/// monogram tile in the game's hue.
fn row_icon(
    game: Option<&GameEntity>,
    game_id: uuid::Uuid,
    theme: &Theme,
    media_root: Option<&Path>,
    art_cache: &HashMap<String, CachedImage>,
) -> AnyElement {
    let source = game.and_then(|game| {
        artwork::resolve(game, media_root, &[ArtworkKind::Icon, ArtworkKind::Poster])
    });
    if let Some(image) = source
        .as_ref()
        .and_then(|source| artwork::image(source, art_cache))
    {
        return image
            .w(px(36.0))
            .h(px(36.0))
            .rounded(px(8.0))
            .object_fit(ObjectFit::Cover)
            .into_any_element();
    }
    let monogram = game.map_or_else(|| "?".to_owned(), |game| game_monogram(&game.title));
    div()
        .w(px(36.0))
        .h(px(36.0))
        .rounded(px(8.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(hsla(cover_hue(game_id), 0.45, 0.24, 1.0))
        .text_xs()
        .font_bold()
        .text_color(theme.colors.foreground.opacity(0.9))
        .child(monogram)
        .into_any_element()
}

/// One row of the local activity feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityRow {
    pub game_id: uuid::Uuid,
    pub title: String,
    pub running: bool,
    pub playtime_seconds: u64,
    pub sessions: u64,
    pub last_played: Option<DateTime<Utc>>,
}

/// Builds the local activity feed: running games first, then most recently played, then playtime.
pub fn recent_activity(games: &[GameEntity], limit: usize) -> Vec<ActivityRow> {
    let mut rows: Vec<ActivityRow> = games
        .iter()
        .filter_map(|game| {
            let details = EffectiveDetails::of(game);
            let running = game.state.is_running();
            let row = ActivityRow {
                game_id: game.id,
                title: game.title.clone(),
                running,
                playtime_seconds: details.playtime_seconds,
                sessions: details.play_count,
                last_played: details.last_played,
            };
            (row.running
                || row.last_played.is_some()
                || row.playtime_seconds > 0
                || row.sessions > 0)
                .then_some(row)
        })
        .collect();
    rows.sort_by(|a, b| {
        b.running
            .cmp(&a.running)
            .then_with(|| b.last_played.cmp(&a.last_played))
            .then_with(|| b.playtime_seconds.cmp(&a.playtime_seconds))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    rows.truncate(limit);
    rows
}

/// Renders the local activity feed rows. Clicking a row opens that game's detail page.
pub fn render_local_activity_feed(
    games: &[GameEntity],
    theme: &Theme,
    now: DateTime<Utc>,
    limit: usize,
    state: &Entity<LauncherState>,
    media_root: Option<&Path>,
    art_cache: &HashMap<String, CachedImage>,
) -> Div {
    let rows = recent_activity(games, limit);
    if rows.is_empty() {
        return div()
            .w_full()
            .text_xs()
            .text_color(theme.colors.muted_foreground)
            .child(
                "No local play activity yet. Launch a game or browse your library; sessions and playtime from this device will appear here.",
            );
    }
    let mut list = div().flex().flex_col().gap(px(6.0)).w_full();
    for (index, row) in rows.into_iter().enumerate() {
        let state_entity = state.clone();
        let game_id = row.game_id;
        let game = games.iter().find(|game| game.id == row.game_id);
        let icon = div()
            .relative()
            .w(px(36.0))
            .h(px(36.0))
            .flex_shrink_0()
            .child(row_icon(game, game_id, theme, media_root, art_cache))
            .when(row.running, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .right(px(-2.0))
                        .bottom(px(-2.0))
                        .w(px(10.0))
                        .h(px(10.0))
                        .rounded_full()
                        .border_2()
                        .border_color(theme.colors.muted)
                        .bg(theme.colors.success),
                )
            });
        let when = match (row.running, row.last_played) {
            (true, _) => "Now playing".to_owned(),
            (false, Some(ts)) => format!("Last played {}", format_relative(ts, now)),
            (false, None) => "Played before".to_owned(),
        };
        let sessions_label = match row.sessions {
            0 => String::new(),
            1 => "1 session".to_owned(),
            n => format!("{n} sessions"),
        };
        let mut meta_parts = Vec::new();
        meta_parts.push(when);
        if row.playtime_seconds > 0 {
            meta_parts.push(format!("{} played", format_playtime(row.playtime_seconds)));
        } else {
            meta_parts.push("Playtime not recorded".to_owned());
        }
        if !sessions_label.is_empty() {
            meta_parts.push(sessions_label);
        }
        list = list.child(
            div()
                .id(("local-activity-row", index))
                .flex()
                .items_center()
                .gap(px(10.0))
                .w_full()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(8.0))
                .border_1()
                .border_color(if row.running {
                    theme.colors.success.opacity(0.45)
                } else {
                    theme.colors.border.opacity(0.75)
                })
                .bg(theme.colors.muted.opacity(0.65))
                .cursor_pointer()
                .hover(|s| s.border_color(theme.colors.primary.opacity(0.6)))
                .on_click(move |_, _, cx| {
                    state_entity.update(cx, |s, cx| s.navigate(Route::GameDetail(game_id), cx));
                })
                .child(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(theme.colors.foreground)
                                .child(row.title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(if row.running {
                                    theme.colors.success
                                } else {
                                    theme.colors.muted_foreground
                                })
                                .child(meta_parts.join(" · ")),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.colors.muted_foreground)
                        .flex_shrink_0()
                        .child("Open"),
                ),
        );
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use lapis_domain::{GameState, PlaytimeLedger};

    fn game(title: &str, state: GameState) -> GameEntity {
        let Ok(canonical) = lapis_domain::CanonicalId::parse("test:activity") else {
            panic!("test canonical id must parse");
        };
        let mut entity = GameEntity::new(canonical, title);
        entity.state = state;
        entity
    }

    #[test]
    fn feed_orders_running_then_recent_then_playtime_and_skips_unplayed() {
        let now = Utc::now();
        let mut running = game("Running Game", GameState::Running);
        running
            .playtime
            .record_session("pc", now - Duration::hours(1), 120);
        let mut recent = game("Recent Game", GameState::Installed);
        recent
            .playtime
            .record_session("pc", now - Duration::hours(3), 600);
        let mut older = game("Older Game", GameState::Installed);
        older
            .playtime
            .record_session("pc", now - Duration::days(2), 7200);
        let mut unplayed = game("Unplayed Game", GameState::Installed);
        unplayed.playtime = PlaytimeLedger::default();

        let rows = recent_activity(&[recent.clone(), unplayed, older, running], 10);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].title, "Running Game");
        assert!(rows[0].running);
        assert_eq!(rows[1].title, "Recent Game");
        assert_eq!(rows[1].playtime_seconds, 600);
        assert_eq!(rows[1].sessions, 1);
        assert_eq!(rows[2].title, "Older Game");
        assert_eq!(recent_activity(&[recent], 0).len(), 0);
    }
}
