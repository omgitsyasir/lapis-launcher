//! What was played on this computer lately. Nothing of it is sent anywhere.

use rune::{El, col, el, row, spacer, text};
use rusqlite::{Connection, OpenFlags};

use super::connection::dot;
use crate::data::Game;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{note, section};
use crate::views::widgets::picture;

const ROWS: usize = 6;

/// Running games first, then the last played, then the most played.
pub(super) fn order(s: &State) -> Vec<usize> {
    let mut places: Vec<usize> = (0..s.games.len())
        .filter(|at| {
            let game = &s.games[*at];
            s.run(game).is_some() || game.days_ago.is_some() || game.seconds > 0
        })
        .collect();
    let rank = |at: &usize| {
        let game = &s.games[*at];
        (
            s.run(game).is_none(),
            game.days_ago.unwrap_or(i64::MAX),
            std::cmp::Reverse(game.seconds),
            game.title.to_lowercase(),
        )
    };
    places.sort_by_cached_key(rank);
    places.truncate(ROWS);
    places
}

fn words(s: &State, game: &Game) -> String {
    let when = match s.run(game) {
        Some(_) => "Playing now".to_owned(),
        None => game.last_played(),
    };
    let sessions = match game.sessions {
        0 => String::new(),
        1 => " · 1 session".into(),
        n => format!(" · {n} sessions"),
    };
    match game.seconds {
        0 => format!("{when} · playtime not recorded{sessions}"),
        _ => format!("{when} · {}{sessions}", game.played()),
    }
}

pub fn card(s: &State) -> El {
    let mut card = section("Played lately on this computer");
    let places = order(s);
    if places.is_empty() {
        return card.child(note("Nothing yet. Games you play from Lapis appear here."));
    }
    for at in places {
        let game = &s.games[at];
        let mut line = row()
            .key(format!("discord-recent-{}", game.id))
            .role("button")
            .label(format!("Open {}", game.title))
            .focusable(true)
            .w_full()
            .py(6.0)
            .px(8.0)
            .gap(12.0)
            .radius(9.0)
            .center_y()
            .hover(veil(0.05))
            .on_press(move |s: &mut State| s.open(at, "none"))
            .child(
                el().size(63.0, 36.0)
                    .radius(6.0)
                    .clip_rounded(6.0)
                    .child(picture(&game.art.thumb).size(63.0, 36.0)),
            )
            .child(
                col()
                    .shrink()
                    .gap(4.0)
                    .child(
                        text(game.title.clone())
                            .font(STRONG)
                            .color(ink())
                            .truncate(),
                    )
                    .child(text(words(s, game)).font(LABEL).color(muted()).truncate()),
            )
            .child(spacer());
        if s.run(game).is_some() {
            line = line.child(dot(green()));
        }
        card = card.child(line);
    }
    card
}

/// Unlocked and total achievements of a library game, read from the library's file.
pub fn achievements(game: &str) -> Option<(u32, u32)> {
    // Tests have no library, and must not find the player's.
    if cfg!(test) || std::env::var_os("LAPIS_TRIAL_MOCK").is_some() {
        return None;
    }
    let file = crate::extensions::data_dir()?.join("records.db");
    let con = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    count(&con, game).ok().filter(|(_, total)| *total > 0)
}

pub(super) fn count(con: &Connection, game: &str) -> rusqlite::Result<(u32, u32)> {
    con.query_row(
        "SELECT (SELECT COUNT(DISTINCT u.api_name) FROM achievement_unlocks u
                 JOIN achievements a ON a.game_id = u.game_id AND a.api_name = u.api_name
                 WHERE u.game_id = ?1 AND u.unlocked_at IS NOT NULL),
                (SELECT COUNT(*) FROM achievements WHERE game_id = ?1)",
        [game],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}
