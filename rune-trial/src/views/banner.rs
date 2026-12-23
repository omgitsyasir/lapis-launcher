//! The top of a game page: one wide hero with the game's logo on it, then Play and the facts.

use rune::{Color, El, Icon, Spring, Transition, col, el, icon, row, spacer, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, game: &Game, index: usize, room: f32, height: f32) -> El {
    // Wide and short, so the tabs stay in view below it.
    let tall = (room * 0.3).min(height * 0.48).max(260.0);
    col()
        .w_full()
        .px(PAD)
        .py(18.0)
        .gap(18.0)
        .child(hero(s, game, index, room, tall))
        .child(actions(game, index))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(if game.installed {
                    super::badges::pill(&icons::CHECK, "Installed", GREEN)
                } else {
                    super::badges::pill(&icons::DOWNLOAD, "Not installed", MUTED)
                })
                .child(super::badges::all(&game.meta, s.drive).shrink()),
        )
}

fn hero(s: &State, game: &Game, index: usize, width: f32, height: f32) -> El {
    let p = game.art.palette;
    let tint = if s.favourites.contains(&game.id) {
        p.accent()
    } else {
        TEXT
    };
    let top = row()
        .pin(Some(14.0), Some(14.0), Some(14.0), None)
        .child(
            outline("back", &icons::BACK, "Library", TEXT)
                .fill(Color::BLACK.alpha(0.55))
                .on_press(|s: &mut State| s.back()),
        )
        .child(spacer())
        .child(
            outline("favourite", &icons::STAR, "Favorite", tint)
                .fill(Color::BLACK.alpha(0.55))
                .on_press(move |s: &mut State| s.toggle_favourite(index)),
        );
    el().w_full()
        .h(height)
        .clip_rounded(16.0)
        .fill(PANEL)
        .shadow(18.0, 60.0, p.accent().alpha(0.22))
        .child(
            fill(picture(&game.art.hero))
                .matched(format!("{}-{}", s.flight, game.id))
                .transition(Transition::opacity())
                .transition_motion(Spring::new(0.6, 0.0), Spring::new(0.3, 0.0)),
        )
        // A shade along the bottom keeps the studio's name readable.
        .child(fill(el()).linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, Color::BLACK.alpha(0.0)),
                (0.6, Color::BLACK.alpha(0.0)),
                (1.0, Color::BLACK.alpha(0.8)),
            ],
        ))
        .child(
            fill(col())
                .center()
                .center_y()
                .child(title_art(game, width * 0.36, height * 0.55)),
        )
        .child(
            el().pin(Some(22.0), None, None, Some(16.0))
                .child(text(game.developer.clone()).font(STRONG).color(TEXT)),
        )
        .child(top)
}

fn fact(glyph: &'static Icon, value: String, label: &'static str) -> El {
    row()
        .gap(10.0)
        .center_y()
        .child(icon(glyph, 18.0).color(MUTED))
        .child(
            col()
                .gap(3.0)
                .child(text(value).font(STRONG).color(TEXT))
                .child(text(label).font(LABEL).color(MUTED)),
        )
}

fn actions(game: &Game, index: usize) -> El {
    let (glyph, label) = if game.installed {
        (&icons::PLAY, "Play")
    } else {
        (&icons::DOWNLOAD, "Install")
    };
    let main = action("primary", glyph, label, game.art.palette)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| s.play(index, tx));
    let played = match game.seconds {
        0 => "None yet".into(),
        _ => game.played().replace(" played", ""),
    };
    let last = match game.days_ago {
        None => "Never".into(),
        Some(0) => "Today".into(),
        Some(days) => format!("{days}d ago"),
    };
    let size = game
        .size_gb
        .map_or_else(|| "–".into(), |gb| format!("{gb:.1} GB"));
    row()
        .w_full()
        .gap(34.0)
        .center_y()
        .child(main)
        .child(spacer())
        .child(fact(&icons::CLOCK, played, "Played"))
        .child(fact(&icons::CALENDAR, last, "Last played"))
        .child(fact(&icons::DRIVE, size, "On disk"))
}
