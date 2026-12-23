//! The top of a game page, after the Svelte launcher's: a hero band with the logo where
//! Steam pins it, then Play, the play stats and the status chips.

use rune::{El, Icon, Spring, Transition, col, el, icon, row, spacer, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::steam::Pin;
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn view(s: &State, game: &Game, index: usize, room: f32, window: f32) -> El {
    let tall = (window * 0.38).clamp(260.0, 420.0);
    col()
        .w_full()
        .px(PAD)
        .py(12.0)
        .child(hero(s, game, room, tall))
        .child(actions(s, game, index))
        .child(chips(s, game))
}

/// The logo, contained in its share of the band and held at its pin.
fn logo(game: &Game, width: f32, height: f32) -> El {
    // The band's logo area: 24 left, 20 top and right, 52 bottom.
    let (left, top, area_w, area_h) = (24.0, 20.0, width - 44.0, height - 72.0);
    let spot = game.meta.logo;
    let Some((pixels, ratio)) = &game.art.logo else {
        return el()
            .pin(Some(left), None, None, Some(52.0))
            .child(text(game.title.clone()).font(HUGE).color(TEXT));
    };
    let fitted = (area_w * spot.width).min(area_h * spot.height * ratio);
    let size = (fitted, fitted / ratio);
    let centre = left + (area_w - size.0) / 2.0;
    let (x, y) = match spot.pin {
        Pin::BottomLeft => (left, top + area_h - size.1),
        Pin::BottomCenter => (centre, top + area_h - size.1),
        Pin::CenterCenter => (centre, top + (area_h - size.1) / 2.0),
        Pin::UpperCenter => (centre, top),
        Pin::UpperLeft => (left, top),
    };
    el().pin(Some(x), Some(y), None, None)
        .label(game.title.clone())
        .size(size.0, size.1)
        .pixels_fit(pixels, rune::SurfaceFit::Fit)
}

fn hero(s: &State, game: &Game, width: f32, height: f32) -> El {
    let sideways = std::f32::consts::FRAC_PI_2;
    let shade = rgb(7, 7, 11);
    el().w_full()
        .h(height)
        .clip_rounded(16.0)
        .fill(BG)
        .child(
            fill(picture(&game.art.hero))
                .matched(format!("{}-{}", s.flight, game.id))
                .transition(Transition::opacity().combined(Transition::scale(1.03)))
                .transition_motion(Spring::new(0.9, 0.0), Spring::new(0.3, 0.0)),
        )
        // The left and bottom edges fade to the canvas.
        .child(fill(el()).linear_gradient(
            sideways,
            [
                (0.0, shade.alpha(0.75)),
                (0.55, shade.alpha(0.0)),
                (1.0, shade.alpha(0.0)),
            ],
        ))
        .child(fill(el()).linear_gradient(
            0.0,
            [(0.0, BG), (0.45, BG.alpha(0.0)), (1.0, BG.alpha(0.0))],
        ))
        .child(logo(game, width, height))
        .child(
            el().pin(Some(24.0), None, None, Some(16.0)).child(
                text(game.developer.clone())
                    .font(BODY)
                    .color(TEXT.alpha(0.8)),
            ),
        )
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

fn actions(s: &State, game: &Game, index: usize) -> El {
    let p = game.art.palette;
    let (glyph, label) = if game.installed {
        (&icons::PLAY, "Play")
    } else {
        (&icons::DOWNLOAD, "Install")
    };
    let main = action("primary", glyph, label, p)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| s.play(index, tx));
    let tint = if s.prefs.favourites.contains(&game.id) {
        p.accent()
    } else {
        MUTED
    };
    let favourite = outline("favourite", &icons::STAR, "", tint)
        .h(42.0)
        .on_press(move |s: &mut State| s.toggle_favourite(index));
    let played = match game.seconds {
        0 => "None yet".into(),
        t if t < 3600 => format!("{}m", (t / 60).max(1)),
        t => format!("{}h {:02}m", t / 3600, t % 3600 / 60),
    };
    let size = game
        .size_gb
        .map_or_else(|| "Unknown".into(), |gb| format!("{gb:.1} GB"));
    row()
        .w_full()
        .py(16.0)
        .gap(12.0)
        .center_y()
        .child(main)
        .child(favourite)
        .child(spacer())
        .child(
            row()
                .gap(28.0)
                .child(fact(&icons::CLOCK, played, "Played"))
                .child(fact(&icons::CALENDAR, game.last_date(), "Last played"))
                .child(fact(&icons::DRIVE, size, "On disk")),
        )
}

fn chips(s: &State, game: &Game) -> El {
    let installed = if game.installed {
        super::badges::pill(&icons::CHECK, "Installed", GREEN)
    } else {
        super::badges::pill(&icons::DOWNLOAD, "Not installed", MUTED)
    };
    let sync = if s.drive {
        super::badges::pill(&icons::GOOGLE_DRIVE, "Google Drive", GREEN)
    } else {
        super::badges::pill(&icons::CLOUD, "Not synced", MUTED)
    };
    row().w_full().gap(8.0).child(installed).child(sync)
}
