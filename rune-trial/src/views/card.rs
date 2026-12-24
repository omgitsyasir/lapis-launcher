//! A game's tile, and the small marks and lines that say how it stands.

use lapis_domain::GameSyncKind;
use rune::{Color, El, Icon, KeyEvent, Span, Tx, col, el, icon, row, text};

use super::widgets::{fill, picture};
use crate::areas::library::{bulk, keys, memo, menu};
use crate::art::{CARD, POSTER};
use crate::data::Game;
use crate::icons;
use crate::live::Run;
use crate::logic::search::{SearchScope, title_highlight_indices};
use crate::state::State;
use crate::theme::*;

/// Tiles in the library itself can be chosen and are under the arrow keys.
pub const LIBRARY: &str = "grid";

/// The characters of a title the library's search asked for.
pub fn searched(s: &State, title: &str) -> Vec<usize> {
    let scope = SearchScope::from_pref(&s.ui.library_search_scope);
    let wanted = s.query.text.trim();
    if wanted.is_empty() || !matches!(scope, SearchScope::All | SearchScope::Title) {
        return Vec::new();
    }
    title_highlight_indices(title, wanted)
}

/// One line of text with some characters picked out.
pub fn marked(words: &str, marks: &[usize]) -> El {
    let line = text(words.to_string()).font(STRONG).color(ink());
    if marks.is_empty() {
        return line.truncate();
    }
    let spans: Vec<Span> = words
        .char_indices()
        .enumerate()
        .filter(|(at, _)| marks.binary_search(at).is_ok())
        .map(|(_, (from, c))| {
            let span = Span::new(from, from + c.len_utf8());
            Span {
                underline: Some(blue()),
                ..span.color(blue())
            }
        })
        .collect();
    line.spans(spans).truncate()
}

/// What a game is doing, or how much it was played, and the colour to say it in.
pub fn state_line(s: &State, game: &Game) -> (String, Color) {
    match s.run(game) {
        Some(Run::Running) => return ("Playing now".into(), green()),
        Some(Run::Paused) => return ("Suspended".into(), amber()),
        Some(Run::Starting) => return ("Starting…".into(), green()),
        Some(Run::Stopping) => return ("Stopping…".into(), amber()),
        None => {}
    }
    if let Some(job) = s.job(game) {
        let done = job.total.filter(|&t| t > 0);
        let said = done.map_or("Installing…".into(), |total| {
            format!("Installing {}%", (job.done * 100 / total).min(100))
        });
        return (said, blue());
    }
    use lapis_domain::GameState::{Broken, Queued, Staged};
    match s.entities.get(game.record()).map(|e| e.state) {
        Some(Broken) => ("Needs repair".into(), red()),
        Some(Staged) => ("Needs setting up".into(), amber()),
        Some(Queued) => ("Waiting to install".into(), blue()),
        _ if game.installed => (game.played(), muted()),
        _ => ("Not installed".into(), muted()),
    }
}

/// A size in the unit that suits it.
pub fn size_text(bytes: f64) -> String {
    match bytes {
        b if b < 1e6 => format!("{:.0} KB", (b / 1e3).ceil()),
        b if b < 1e9 => format!("{:.0} MB", b / 1e6),
        b if b < 1e10 => format!("{:.1} GB", b / 1e9),
        b => format!("{:.0} GB", b / 1e9),
    }
}

/// Pin, favourite and cloud marks. Nothing when there is nothing to say.
pub fn standing(s: &State, index: usize) -> Vec<(&'static Icon, &'static str, Color)> {
    let library = memo::index(s);
    let Some(row) = memo::row(s, &library, index) else {
        return Vec::new();
    };
    let mut marks = Vec::new();
    if row.conflict {
        marks.push((
            &icons::CLOUD_ALERT,
            "Its saves differ between devices",
            amber(),
        ));
    } else {
        match row.facts.sync {
            GameSyncKind::Synced => marks.push((&icons::CLOUD, "Saves are synced", green())),
            GameSyncKind::Pending => {
                marks.push((&icons::CLOUD, "Saves wait to be synced", amber()));
            }
            GameSyncKind::Syncing => marks.push((&icons::CLOUD_SYNC, "Syncing saves", blue())),
            GameSyncKind::NotSynced | GameSyncKind::Conflict => {}
        }
    }
    if row.pinned {
        marks.push((&icons::PIN, "Pinned", blue()));
    }
    if row.favourite {
        marks.push((&icons::STAR, "Favourite", amber()));
    }
    marks
}

pub fn marks(s: &State, index: usize) -> El {
    let mut line = row().gap(7.0).center_y();
    for (glyph, name, tint) in standing(s, index) {
        line = line.child(
            el().key(name)
                .label(name)
                .help(name)
                .child(icon(glyph, 12.0).color(tint)),
        );
    }
    line
}

/// What pressing a tile of the library does: with Ctrl it chooses the game, with Shift all up
/// to it, and while games are chosen a plain press goes on choosing.
pub fn press(s: &mut State, tx: &mut Tx, index: usize, slot: &str) {
    let held = tx.mods();
    if held.shift {
        bulk::extend(s, index);
    } else if held.cmd || !s.areas.library.selected.is_empty() {
        bulk::toggle(s, index);
    } else {
        s.areas.library.cursor = s.games.get(index).map(|g| g.id.clone());
        s.open(index, slot);
    }
}

/// Gives a tile or row of the library its press, keys and menu.
pub fn alive(tile: El, index: usize) -> El {
    let tile = tile
        .on_press(move |s: &mut State, tx: &mut Tx| press(s, tx, index, LIBRARY))
        // Before the tile takes Space for a press of its own.
        .on_key_preview(move |s: &mut State, event: &KeyEvent, tx: &mut Tx| {
            s.areas.library.cursor = s.games.get(index).map(|g| g.id.clone());
            keys::key(s, event, tx)
        });
    menu::on(tile, index)
}

pub fn chosen(s: &State, game: &Game) -> bool {
    s.areas.library.selected.contains(game.record())
}

pub fn under_cursor(s: &State, game: &Game) -> bool {
    s.areas.library.cursor.as_ref() == Some(&game.id)
}

/// The box that chooses a game. It shows on hover, and always while games are chosen.
pub fn tick(s: &State, index: usize) -> El {
    let on = s.games.get(index).is_some_and(|g| chosen(s, g));
    let tick = el()
        .key("tick")
        .role("checkbox")
        .label("Choose this game")
        .checked(on)
        .size(24.0, 24.0)
        .radius(7.0)
        .center()
        .fill(if on { blue() } else { Color::BLACK.alpha(0.6) })
        .border(1.5, Color::WHITE.alpha(if on { 0.0 } else { 0.55 }))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if tx.mods().shift {
                bulk::extend(s, index);
            } else {
                bulk::toggle(s, index);
            }
        });
    let tick = if on {
        tick.child(icon(&icons::CHECK, 13.0).color(Color::WHITE))
    } else {
        tick
    };
    if s.areas.library.selected.is_empty() {
        tick.group_opacity(0.0, 1.0)
    } else {
        tick
    }
}

/// The wide capsule, or the tall poster.
pub fn game_card(s: &State, index: usize, slot: &str, width: f32, tall: bool) -> El {
    let game: &Game = &s.games[index];
    let p = game.art.palette;
    let (pixels, size) = if tall {
        (&game.art.poster, POSTER)
    } else {
        (&game.art.card, CARD)
    };
    let height = width * size.1 as f32 / size.0 as f32;
    let library = slot == LIBRARY;
    let running = s.run(game).is_some();
    let glyph = if game.installed {
        &icons::PLAY
    } else {
        &icons::DOWNLOAD
    };
    // Hovering the tile brings up its play button and an accent rim.
    let mut frame = el()
        .key("frame")
        .size(width, height)
        .radius(12.0)
        .shadow(10.0, 28.0, p.accent().alpha(0.18))
        .child(
            fill(picture(pixels))
                .radius(12.0)
                .matched(format!("{slot}-{}", game.id)),
        );
    let rim = |tint: Color, wide: f32| fill(el()).radius(12.0).border(wide, tint);
    frame = if library && chosen(s, game) {
        frame.child(rim(blue(), 3.0))
    } else if library && under_cursor(s, game) {
        frame.child(rim(ink(), 2.5))
    } else if running {
        frame.child(rim(green(), 2.0))
    } else {
        frame.child(rim(p.accent(), 1.5).group_opacity(0.0, 1.0))
    };
    frame = frame.child(
        el().pin(None, None, Some(9.0), Some(9.0))
            .size(34.0, 34.0)
            .radius(9.0)
            .center()
            .fill(p.accent())
            .group_opacity(0.0, 1.0)
            .group_scale(1.08)
            .child(icon(glyph, 14.0).color(p.on_accent())),
    );
    if !standing(s, index).is_empty() {
        frame = frame.child(
            row()
                .pin(None, Some(8.0), Some(8.0), None)
                .h(24.0)
                .px(7.0)
                .radius(7.0)
                .center_y()
                .fill(Color::BLACK.alpha(0.66))
                .child(marks(s, index)),
        );
    }
    if library {
        frame = frame.child(
            el().pin(Some(8.0), Some(8.0), None, None)
                .child(tick(s, index)),
        );
    }
    let (state, tint) = state_line(s, game);
    let detail = match game.size_gb {
        Some(size) if width > 250.0 && game.installed => {
            format!("{state}  ·  {}", size_text(size * 1e9))
        }
        _ => state,
    };
    let title = if library {
        marked(&game.title, &searched(s, &game.title))
    } else {
        marked(&game.title, &[])
    };
    let tile = col()
        .key(game.id.clone())
        .role("button")
        .label(game.title.clone())
        .focusable(true)
        .w(width)
        .gap(8.0)
        .hover_group()
        .hover_scale(if s.ui.reduce_motion { 1.0 } else { 1.035 })
        .press_scale(0.97)
        .child(frame)
        .child(title)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(text(detail).font(LABEL).color(tint).truncate())
                .child(el().grow(1.0))
                .child(super::badges::marks(&game.meta)),
        );
    if library {
        return alive(tile, index);
    }
    let slot = slot.to_string();
    menu::on(
        tile.on_press(move |s: &mut State| s.open(index, &slot)),
        index,
    )
}
