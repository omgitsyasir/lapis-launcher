//! Fetching a game's details again from its store, and stopping that.

use lapis_domain::GameEntity;
use lapis_engine::EngineError;
use lapis_launcher_core::steam_snapshot;
use rune::{El, row};
use uuid::Uuid;

use super::{change, keep};
use crate::icons;
use crate::state::State;
use crate::views::controls::*;
use crate::views::widgets::outline;

/// News, requirements and the DLC list come from a cache of their own. Best effort: the
/// refresh itself has worked by now.
async fn renew_cache(b: &lapis_launcher_core::Backend, game: &GameEntity) {
    let id = game.canonical_id.to_string();
    let Some(app) = id.strip_prefix("steam:").map(String::from) else {
        return;
    };
    if b.is_mock() {
        return;
    }
    let data = b.data_dir();
    let fetch = move || steam_snapshot::load_or_fetch(data.as_deref(), &app, true);
    let _ = tokio::task::spawn_blocking(fetch).await;
}

/// Asks the store again: into the gaps only, or with `replace` over what it said before.
pub fn start(s: &mut State, game: usize, replace: bool) {
    change(
        s,
        game,
        "refresh",
        move |b, id: Uuid| async move {
            let done = b.refresh_metadata(id, replace).await?;
            renew_cache(&b, &done.game).await;
            Ok::<_, EngineError>(done)
        },
        |s, _, answer| match answer {
            Ok(done) => {
                let title = done.game.title.clone();
                let id = done.game.id;
                keep(s, done.game);
                // New save rules may point at saves that were not known before.
                crate::areas::sync::import_existing_saves(s, id);
                let skipped = if done.skipped.is_empty() {
                    ""
                } else {
                    "Some launch or save settings of yours were kept as they are."
                };
                s.toast(format!("{title} is up to date"), skipped);
                s.reload_library();
            }
            Err(why) => s.toast_bad("The details were not refreshed", why),
        },
    );
}

fn stop(s: &mut State, game: usize) {
    change(
        s,
        game,
        "refresh-stop",
        |b, id| async move { b.cancel_metadata_refresh(id).await },
        |s, _, answer| match answer {
            Ok(true) => s.toast("Refresh stopped", "The details stay as they were."),
            Ok(false) => s.toast(
                "Nothing to stop",
                "The refresh is already writing its answer.",
            ),
            Err(why) => s.toast_bad("The refresh was not stopped", why),
        },
    );
}

fn running(s: &State, game: usize) -> bool {
    let record = s.games.get(game).map(|g| g.record());
    record.is_some_and(|record| s.areas.edit.is_busy("refresh", record))
}

/// The refresh button beside Play; while it runs, the button stops it.
pub fn button(s: &State, game: usize) -> El {
    if running(s, game) {
        return outline(
            "refresh",
            &icons::STOP,
            "Stop refreshing",
            crate::theme::muted(),
        )
        .on_press(move |s: &mut State| stop(s, game));
    }
    outline("refresh", &icons::REFRESH, "", crate::theme::muted())
        .label("Refresh details")
        .help("Refresh details from the store")
        .on_press(move |s: &mut State| start(s, game, false))
}

pub fn card(s: &State, game: usize, entity: &GameEntity) -> El {
    let from = entity.metadata.source.as_deref().unwrap_or("the store");
    let words = format!(
        "Asks {from} about the game again: its texts, pictures, DLC and news. What you wrote or \
         chose yourself always stays."
    );
    let buttons = if running(s, game) {
        row().gap(10.0).center_y().child(note("Refreshing…")).child(
            crate::views::controls::button("refresh-stop", &icons::STOP, "Stop")
                .on_press(move |s: &mut State| stop(s, game)),
        )
    } else {
        row()
            .gap(10.0)
            .flex_wrap()
            .child(
                crate::views::controls::button(
                    "refresh-gaps",
                    &icons::REFRESH,
                    "Fill in what is missing",
                )
                .on_press(move |s: &mut State| start(s, game, false)),
            )
            .child(
                crate::views::controls::button(
                    "refresh-all",
                    &icons::DOWNLOAD,
                    "Replace the store's details",
                )
                .on_press(move |s: &mut State| start(s, game, true)),
            )
    };
    section("Details from the store")
        .gap(14.0)
        .child(note(words))
        .child(buttons)
}
