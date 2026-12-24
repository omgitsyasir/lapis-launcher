//! What every part of this area uses: answers on their way, busy buttons and plain words.

use chrono::{DateTime, Local, Utc};
use lapis_engine::EngineError;
use lapis_launcher_core::Backend;
use rune::{Color, El, Icon, col, icon, row, spacer, text};
use uuid::Uuid;

use super::GamePage;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note};
use crate::views::widgets::panel;

/// Something asked of the engine.
#[derive(Default)]
pub enum Loaded<T> {
    #[default]
    Waiting,
    Ready(T),
    Failed(String),
}

impl<T> Loaded<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Loaded::Ready(value) => Some(value),
            _ => None,
        }
    }

    /// Draws the value, or says that it is coming or why it is not.
    pub fn view(&self, coming: &str, draw: impl FnOnce(&T) -> El) -> El {
        match self {
            Loaded::Waiting => note(coming),
            Loaded::Ready(value) => draw(value),
            Loaded::Failed(why) => warning(red(), why),
        }
    }
}

impl<T> From<Result<T, String>> for Loaded<T> {
    fn from(answer: Result<T, String>) -> Self {
        answer.map_or_else(Loaded::Failed, Loaded::Ready)
    }
}

/// The library id of a game, unless it is one of the made-up demo games.
pub fn id_of(s: &State, index: usize) -> Option<Uuid> {
    Uuid::parse_str(s.games.get(index)?.record()).ok()
}

/// Asks about the open game; the answer is dropped once another game is open.
pub fn read<T, F, W>(s: &mut State, work: W, put: fn(&mut GamePage, Loaded<T>))
where
    T: Send + 'static,
    F: Future<Output = Result<T, EngineError>> + Send,
    W: FnOnce(Backend, Uuid) -> F + Send + 'static,
{
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    s.ask(
        move |backend| work(backend, id),
        move |s, answer| {
            if s.areas.launch.game.id == Some(id) {
                put(&mut s.areas.launch.game, answer.into());
            }
        },
    );
}

pub fn busy(s: &State, key: &str) -> bool {
    s.areas.launch.busy.contains(key)
}

/// Runs what a button asks for, once at a time. A failure is told under `failed`.
pub fn act<T, F, W>(
    s: &mut State,
    key: impl Into<String>,
    failed: &'static str,
    work: W,
    then: impl FnOnce(&mut State, T) + Send + 'static,
) where
    T: Send + 'static,
    F: Future<Output = Result<T, EngineError>> + Send,
    W: FnOnce(Backend) -> F + Send + 'static,
{
    let key = key.into();
    if !s.areas.launch.busy.insert(key.clone()) {
        return;
    }
    s.ask(work, move |s, answer| {
        s.areas.launch.busy.remove(&key);
        match answer {
            Ok(value) => then(s, value),
            Err(why) => s.toast_bad(failed, why),
        }
    });
}

/// A button that waits while its work runs.
pub fn work_button(
    s: &State,
    key: &str,
    glyph: &'static Icon,
    label: &str,
    press: impl Fn(&mut State) + 'static,
) -> El {
    if busy(s, key) {
        return button(key, &crate::icons::CLOCK, "Working…").opacity(0.6);
    }
    button(key, glyph, label).on_press(move |s: &mut State| press(s))
}

/// Takes in a game the engine just changed.
pub fn keep(s: &mut State, game: lapis_engine::GameEntity) {
    s.entities.insert(game.id.to_string(), game);
}

/// A titled card with something at the end of its first line.
pub fn card(glyph: &'static Icon, title: &str, end: El) -> El {
    panel().w_full().padding(20.0).gap(12.0).child(
        row()
            .w_full()
            .gap(10.0)
            .center_y()
            .child(icon(glyph, 18.0).color(muted()))
            .child(text(title.to_string()).font(HEADING).color(ink()))
            .child(spacer())
            .child(end),
    )
}

/// A line inside a card that folds more out under itself.
pub fn details(s: &State, key: &str, title: &str, body: impl FnOnce() -> El) -> El {
    let open = s.form.unfolded.contains(key);
    let at = key.to_string();
    let glyph = if open {
        &crate::icons::UP
    } else {
        &crate::icons::DOWN
    };
    let head = row()
        .key(key.to_string())
        .role("button")
        .label(title.to_string())
        .focusable(true)
        .w_full()
        .h(32.0)
        .gap(8.0)
        .center_y()
        .on_press(move |s: &mut State| s.form.fold(&at))
        .child(text(title.to_string()).font(STRONG).color(muted()))
        .child(icon(glyph, 13.0).color(muted()));
    let whole = col().w_full().gap(8.0).child(head);
    if open { whole.child(body()) } else { whole }
}

/// A line worth noticing, in a tinted box.
pub fn warning(tint: Color, words: &str) -> El {
    row()
        .w_full()
        .padding(12.0)
        .gap(10.0)
        .radius(10.0)
        .center_y()
        .fill(tint.alpha(0.08))
        .border(1.0, tint.alpha(0.35))
        .child(icon(&crate::icons::WARNING, 16.0).color(tint))
        .child(
            text(words.to_string())
                .font(LABEL.lh(18.0))
                .color(ink())
                .wrap()
                .grow(1.0)
                .shrink(),
        )
}

pub fn badge(name: &str, tint: Color) -> El {
    row()
        .h(22.0)
        .px(9.0)
        .radius(7.0)
        .center()
        .fill(tint.alpha(0.12))
        .child(text(name.to_string()).font(LABEL).color(tint))
}

/// Buttons in a row that wraps.
pub fn buttons(list: impl IntoIterator<Item = El>) -> El {
    let row = row().w_full().flex_wrap().gap(8.0);
    list.into_iter().fold(row, |row, item| row.child(item))
}

/// One entry of a list: what it is, what is known about it, and what can be done.
pub fn entry(key: String, title: El, detail: String, end: El) -> El {
    let mut words = col().grow(1.0).shrink().gap(5.0).child(title);
    if !detail.is_empty() {
        words = words.child(
            text(detail)
                .font(LABEL.lh(17.0))
                .color(muted())
                .wrap_anywhere(),
        );
    }
    row()
        .key(key)
        .w_full()
        .padding(12.0)
        .gap(12.0)
        .radius(10.0)
        .center_y()
        .fill(veil(0.02))
        .border(1.0, edge())
        .child(words)
        .child(end)
}

pub fn heading(name: &str, badges: impl IntoIterator<Item = El>) -> El {
    let name = text(name.to_string())
        .font(STRONG)
        .color(ink())
        .wrap_anywhere()
        .shrink()
        .max_w_full();
    let row = row().flex_wrap().gap(8.0).center_y().child(name);
    badges.into_iter().fold(row, |row, item| row.child(item))
}

pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1023.95 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

pub fn count(n: usize, one: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {one}{s}")
}

/// How long ago, in words; the date once that is clearer.
pub fn ago(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let minutes = (now - at).num_minutes();
    match minutes {
        ..=0 => "just now".into(),
        1..60 => format!("{minutes} min ago"),
        60..1440 => format!("{} h ago", minutes / 60),
        1440..43200 => format!("{} ago", count((minutes / 1440) as usize, "day")),
        _ => at.with_timezone(&Local).format("%-d %b %Y").to_string(),
    }
}

pub fn moment(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local)
        .format("%-d %b %Y, %H:%M")
        .to_string()
}

/// `words`, cut where a preview ends.
pub fn short(words: &str, most: usize) -> String {
    let flat = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= most {
        return flat;
    }
    flat.chars().take(most).chain(['…']).collect()
}
