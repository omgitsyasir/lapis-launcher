//! One game's Discord tab: what it does differently from the general settings.

use rune::{El, col, row, spacer, text};

use super::options::word_button;
use super::{Scope, connection, keep, links, options, panel, preview, status, typed};
use crate::areas::Section;
use crate::icons;
use crate::logic::discord_health::Tone;
use crate::logic::discord_values::{KEYS, own_count};
use crate::state::{Page, State};
use crate::theme::*;
use crate::views::controls::{button, note, section};

/// The widest the settings get; a line of choices is hard to follow across a large screen.
const WIDEST: f32 = 960.0;

/// Called when a game's Discord tab opens.
pub fn enter_game(s: &mut State, game: usize) {
    let Some(record) = s.games.get(game).map(|g| g.record().to_owned()) else {
        return;
    };
    if s.areas.discord.game.as_ref() != Some(&record) {
        keep::leave_game(s);
        s.areas.discord.game = Some(record);
    }
    s.areas.discord.preview.scope = Scope::Game;
    keep::reload(s, Scope::All);
    keep::reload(s, Scope::Game);
    connection::load(s);
    preview::load_people(s);
    status::look(s);
    preview::refresh(s, Scope::Game);
}

/// Makes the game follow every general setting. What this launcher does not know stays.
pub(super) fn follow_all(s: &mut State) {
    typed::undo(s, Scope::Game, KEYS);
    keep::change(s, Scope::Game, |map| {
        map.retain(|key, _| !KEYS.contains(&key.as_str()));
    });
}

fn head(s: &State, title: &str) -> El {
    let own = own_count(&s.areas.discord.own.now);
    let words = match own {
        0 => format!(
            "{title} follows your general Discord settings. Change anything below and it counts for this game only."
        ),
        1 => format!("{title} differs from your general settings in one option."),
        n => format!("{title} differs from your general settings in {n} options."),
    };
    let general = button("discord-general", &icons::SETTINGS, "General settings").on_press(
        |s: &mut State| {
            s.section = Section::Discord;
            s.visit(Page::Settings);
        },
    );
    let mut actions = row().gap(8.0).child(general);
    if own > 0 {
        actions = actions.child(
            button("discord-follow-all", &icons::REFRESH, "Reset this game").on_press(
                |s: &mut State| {
                    s.confirm(
                        "Use the general settings for this game?",
                        "Everything set here for this game alone is removed, its texts and links too.",
                        "Reset",
                        true,
                        follow_all,
                    );
                },
            ),
        );
    }
    let mut head = section("Discord for this game").child(note(words));
    if let Some(health) = status::health(s).filter(|h| h.tone != Tone::Good) {
        head = head.child(
            row()
                .w_full()
                .gap(10.0)
                .center_y()
                .child(connection::dot(amber()))
                .child(text(health.title).font(LABEL).color(ink()))
                .child(word_button("discord-why", "See why", |s| {
                    s.section = Section::Discord;
                    s.visit(Page::Settings);
                }))
                .child(spacer()),
        );
    }
    head.child(row().pt(6.0).child(actions))
}

pub fn tab(s: &State, game: usize, room: f32) -> El {
    let Some(game) = s.games.get(game) else {
        return col();
    };
    let width = room.min(WIDEST);
    let page = col().w(width).gap(16.0);
    let waiting = keep::waiting(s, Scope::All).or_else(|| keep::waiting(s, Scope::Game));
    if let Some(waiting) = waiting {
        return col().child(page.child(waiting));
    }
    let page = page
        .child(head(s, &game.title))
        .child(panel::view(s, Scope::Game, width))
        .child(options::who(s, Scope::Game))
        .child(options::words(s, Scope::Game))
        .child(options::pictures(s, Scope::Game))
        .child(links::card(s, Scope::Game))
        .child(options::reported(s, Scope::Game));
    // The shell stretches what it gets, so the narrower page sits inside.
    col().child(page)
}
