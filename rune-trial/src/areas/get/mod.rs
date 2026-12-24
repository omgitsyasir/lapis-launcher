//! Getting games: search, adding, installing, transfers and extensions.

mod add;
mod add_done;
mod add_probe;
mod add_view;
mod candidate;
mod details;
mod drop;
pub mod ext;
mod graph;
mod pictures;
mod pose;
mod preview;
mod queue;
mod queue_rules;
mod queue_view;
pub mod saves;
mod search;
mod search_view;
mod settings;
mod space;
pub mod wizard;
mod wizard_view;

use lapis_engine::EngineEvent;
use rune::{El, ScrollSpec, col, el, row, spacer, text};

pub use drop::{catch as catch_drops, hint as drop_hint};
pub use pose::pose;
pub use settings::view as settings;

use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;

#[derive(Default)]
pub struct Store {
    add: add::Adding,
    search: search::Search,
    pictures: pictures::Pictures,
    wizard: Option<wizard::Wizard>,
    queue: queue::Queue,
    ext: ext::Store,
    /// Files from another app are over the window.
    dragging: bool,
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    queue::hear(s, event);
    ext::hear(s, event);
}

pub fn enter_add(s: &mut State) {
    search::enter(s);
}

pub fn add(s: &State, width: f32) -> El {
    add_view::view(s, width)
}

pub fn enter_transfers(s: &mut State) {
    queue::load(s);
}

pub fn transfers(s: &State, width: f32) -> El {
    queue_view::view(s, width)
}

/// A page's scrolling frame: its title, buttons at the end of that line, then the body.
fn page(key: &str, title: &str, buttons: El, body: El) -> El {
    el().key(key.to_string())
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(24.0)
                .gap(18.0)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .child(text(title.to_string()).font(TITLE).color(ink()))
                        .child(spacer())
                        .child(buttons),
                )
                .child(body)
                // Room to scroll the last buttons out from under the corner's cards.
                .child(el().h(80.0)),
        )
}

/// What a page says when it has nothing to list.
fn empty(title: &str, detail: &str) -> El {
    crate::views::widgets::panel()
        .w_full()
        .padding(24.0)
        .gap(8.0)
        .child(text(title.to_string()).font(HEADING).color(ink()))
        .child(
            text(detail.to_string())
                .font(BODY.lh(21.0))
                .color(muted())
                .wrap(),
        )
}

/// A line about a problem, with what to do about it.
fn trouble(words: impl Into<String>) -> El {
    row()
        .w_full()
        .padding(12.0)
        .gap(10.0)
        .radius(10.0)
        .fill(red().alpha(0.08))
        .border(1.0, red().alpha(0.3))
        .child(rune::icon(&crate::icons::WARNING, 16.0).color(red()))
        .child(
            text(words.into())
                .font(BODY.lh(20.0))
                .color(ink())
                .wrap()
                .grow(1.0)
                .shrink(),
        )
}

/// A button that only works while `on`.
fn act(button: El, on: bool, press: impl Fn(&mut State) + 'static) -> El {
    if on {
        button.on_press(move |s: &mut State| press(s))
    } else {
        button.opacity(0.45).disabled(true)
    }
}

/// `12.4 GB`, in the units the store pages use.
fn bytes(count: u64) -> String {
    match count {
        c if c >= 1_000_000_000 => format!("{:.1} GB", c as f64 / 1e9),
        c if c >= 100_000_000 => format!("{:.0} MB", c as f64 / 1e6),
        c if c >= 1_000_000 => format!("{:.1} MB", c as f64 / 1e6),
        c if c >= 1_000 => format!("{:.0} KB", c as f64 / 1e3),
        c => format!("{c} B"),
    }
}

/// Opens a game's page by its record, if the library shows it already.
fn open_record(s: &mut State, record: &str) {
    match s.find(record) {
        Some(index) => s.open(index, "none"),
        None => s.toast(
            "Still adding it",
            "The game shows in the library in a moment",
        ),
    }
}

#[cfg(test)]
mod real_tests;
#[cfg(test)]
mod tests;
