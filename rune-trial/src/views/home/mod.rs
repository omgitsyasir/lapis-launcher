//! Home: the featured card, what was played last, and shelves of the library.

mod featured;

use rune::{Color, El, ScrollSpec, col, el, row, spacer, text};

use super::controls::{button, primary};
use super::widgets::*;
use crate::areas::library::{front::front, menu};
use crate::art::CARD;
use crate::data::Game;
use crate::icons;
use crate::state::{Page, State};
use crate::theme::*;

const PAD: f32 = 28.0;
const STRIP: f32 = 86.0;
const GAP: f32 = 18.0;

/// The page fills the window: the featured card grows with both its width and height.
pub fn view(s: &State, width: f32, height: f32) -> El {
    let room = width - PAD * 2.0;
    let page = col()
        .w_full()
        .px(PAD)
        .py(24.0)
        .gap(20.0)
        .child(text("Home").font(TITLE).color(ink()));
    let games = front(s);
    let page = if games.all.is_empty() {
        page.child(nothing(s))
    } else {
        let mut page = page.child(top(s, room, height));
        if !games.recent.is_empty() {
            page = page
                .child(text("Continue playing").font(HEADING).color(ink()))
                .child(continue_playing(s, &games.recent, room));
        }
        for (name, slot, list) in [
            ("Pinned", "pinned", &games.pinned),
            ("New in the library", "new", &games.new),
            ("Top rated", "rated", &games.rated),
        ] {
            if !list.is_empty() {
                page = page
                    .child(text(name).font(HEADING).color(ink()))
                    .child(cards(s, slot, list, room));
            }
        }
        page.child(
            row()
                .w_full()
                .center_y()
                .child(text("Your library").font(HEADING).color(ink()))
                .child(spacer())
                .child(
                    button("home-library", &icons::LIBRARY, "Show every game")
                        .on_press(|s: &mut State| s.open_library(false)),
                ),
        )
        .child(shelf(s, room))
    };
    col()
        .key("home")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(page)
}

fn top(s: &State, room: f32, height: f32) -> El {
    let ratio = CARD.1 as f32 / CARD.0 as f32;
    let beside = room >= 940.0;
    let share = if beside { room * 0.62 } else { room };
    // Leave the next heading and a first row in view.
    let tallest = ((height - 290.0) / ratio).max(460.0);
    let card = share.min(tallest).min(1500.0).min(room);
    let mut top = row().w_full().gap(24.0).child(featured::view(s, card));
    if beside {
        top = top.child(recent(s, card * ratio + STRIP));
    }
    top
}

/// Nothing to show: either there are no games, or every one of them is hidden.
fn nothing(s: &State) -> El {
    let (title, detail) = if s.games.is_empty() {
        (
            "Welcome to Lapis",
            "Your games will show up here. Search for one you own, or add a folder that holds one.",
        )
    } else {
        (
            "Every game is hidden",
            "The library's Hidden filter lists them, and brings them back.",
        )
    };
    let mut ways = row().gap(10.0);
    if s.games.is_empty() {
        ways = ways
            .child(primary("home-add", "Add a game").on_press(|s: &mut State| s.visit(Page::Add)));
    }
    ways = ways.child(
        button("home-open-library", &icons::LIBRARY, "Open the library")
            .h(38.0)
            .on_press(|s: &mut State| s.open_library(false)),
    );
    panel()
        .key("home-empty")
        .w_full()
        .py(80.0)
        .gap(14.0)
        .center_y()
        .child(text(title).font(HEADING).color(ink()))
        .child(text(detail).font(BODY).color(muted()))
        .child(ways)
}

fn recent(s: &State, height: f32) -> El {
    let fits = ((height - 20.0) / 68.0) as usize;
    let games = front(s);
    // A library nobody played yet still fills the list.
    let played = games.recent.len();
    let more = games.all.iter().filter(|i| !games.recent.contains(i));
    let mut list = panel()
        .grow(1.0)
        .shrink()
        .h(height)
        .padding(10.0)
        .gap(4.0)
        .clip_rounded(14.0)
        .on_hover_change(|s: &mut State, over, _| s.carousel.over_list = over);
    let room_for_more = fits.saturating_sub(played);
    for &i in games
        .recent
        .iter()
        .chain(more.take(room_for_more))
        .take(fits)
    {
        let game = &s.games[i];
        let line = row()
            .key(format!("recent-{i}"))
            .role("button")
            .label(game.title.clone())
            .focusable(true)
            .w_full()
            .h(64.0)
            .px(8.0)
            .gap(12.0)
            .radius(10.0)
            .center_y()
            .fill(if i == s.focus {
                elevated()
            } else {
                Color::TRANSPARENT
            })
            .hover(Color::WHITE.alpha(0.05))
            .press_scale(0.98)
            .on_hover(move |s: &mut State| s.focus = i)
            .on_press(move |s: &mut State| s.open(i, "recent"))
            .child(picture(&game.art.thumb).size(84.0, 48.0).radius(7.0))
            .child(describe(s, game, game.last_played()));
        list = list.child(menu::on(line, i));
    }
    list
}

fn describe(s: &State, game: &Game, detail: String) -> El {
    let (state, tint) = state_line(s, game);
    let busy = s.run(game).is_some() || s.job(game).is_some();
    let (detail, tint) = if busy {
        (state, tint)
    } else {
        (detail, muted())
    };
    col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(
            text(game.title.clone())
                .font(STRONG)
                .color(ink())
                .truncate(),
        )
        .child(text(detail).font(LABEL).color(tint).truncate())
}

/// Rows of recently played games, two abreast when there is room.
fn continue_playing(s: &State, recent: &[usize], room: f32) -> El {
    let columns = if room >= 1300.0 { 2 } else { 1 };
    let item = (room - 26.0 - 8.0 * (columns - 1) as f32) / columns as f32;
    let mut list = panel().w_full().padding(12.0).gap(8.0);
    let shown = &recent[..recent.len().min(3 * columns)];
    for (line, pair) in shown.chunks(columns).enumerate() {
        let mut lane = row().key(format!("lane-{line}")).w_full().gap(8.0);
        for &i in pair {
            lane = lane.child(playing(s, i, item));
        }
        list = list.child(lane);
    }
    list
}

fn playing(s: &State, i: usize, width: f32) -> El {
    let game = &s.games[i];
    let sessions = if game.sessions == 1 {
        "session"
    } else {
        "sessions"
    };
    let detail = format!(
        "{}  ·  {}  ·  {} {sessions}",
        game.last_played(),
        game.played(),
        game.sessions
    );
    let line = row()
        .key(format!("playing-{i}"))
        .role("button")
        .label(format!("Open {}", game.title))
        .focusable(true)
        .w(width)
        .h(64.0)
        .px(12.0)
        .gap(14.0)
        .radius(10.0)
        .center_y()
        .fill(surface())
        .hover(Color::WHITE.alpha(0.04))
        .on_press(move |s: &mut State| s.open(i, "playing"))
        .child(picture(&game.art.thumb).size(70.0, 40.0).radius(7.0))
        .child(describe(s, game, detail))
        .child(marks(s, i))
        .child(super::primary::small(s, i, &format!("playing-go-{i}")));
    menu::on(line, i)
}

/// One row of wide cards, as many as fit.
fn cards(s: &State, slot: &str, list: &[usize], room: f32) -> El {
    let columns = (((room + GAP) / 308.0) as usize).max(2);
    let card = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut line = row().key(format!("shelf-{slot}")).w_full().gap(GAP);
    for &index in list.iter().take(columns) {
        line = line.child(game_card(s, index, slot, card, false));
    }
    // Keeps a short row from being spread out.
    line.child(el())
}

/// The first games of the library.
pub(super) fn shelf(s: &State, room: f32) -> El {
    cards(s, "shelf", &front(s).all, room)
}
