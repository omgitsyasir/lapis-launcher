//! The trailer player and screenshot grid.

use rune::{Color, El, SurfaceFit, col, el, icon, row, text};

use super::widgets::*;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::theme::*;

pub fn view(s: &State, game: &Game, room: f32, height: f32) -> El {
    let mut page = col().gap(18.0);
    if !game.meta.trailers.is_empty() {
        // The whole player fits the window once the header has scrolled away.
        let tallest = (height - 190.0).max(270.0) * 16.0 / 9.0;
        page = page.child(stage(s, game, room.min(960.0).min(tallest)));
    }
    let columns = ((room / 360.0) as usize).max(2);
    let width = (room - 14.0 * (columns - 1) as f32) / columns as f32;
    let mut grid = row().w_full().gap(14.0).flex_wrap();
    for (i, pixels) in s.theatre.shots.iter().enumerate() {
        grid = grid.child(
            picture(pixels)
                .key(format!("shot-{i}"))
                .size(width, width * 9.0 / 16.0)
                .radius(12.0),
        );
    }
    if game.meta.trailers.is_empty() && game.meta.screenshots.is_empty() {
        page = page.child(text("No media for this game.").font(BODY).color(muted()));
    }
    page.child(grid)
}

fn stage(s: &State, game: &Game, width: f32) -> El {
    let theatre = &s.theatre;
    let height = width * 9.0 / 16.0;
    let index = theatre.trailer.min(game.meta.trailers.len() - 1);
    let screen = el()
        .key("stage")
        .size(width, height)
        .clip_rounded(14.0)
        .fill(Color::BLACK)
        .border(1.0, edge());
    let screen = match &theatre.picture {
        Some(player) => screen.child(fill(el()).video(player, SurfaceFit::Fit)),
        None => screen.child(fill(poster(game, index, theatre.loading))),
    };
    let mut bar = row().w(width).gap(8.0).flex_wrap().center_y();
    if theatre.picture.is_some() {
        let (glyph, label) = if theatre.playing {
            (&icons::PAUSE, "Pause")
        } else {
            (&icons::PLAY, "Resume")
        };
        bar = bar.child(
            outline("trailer-toggle", glyph, label, ink())
                .on_press(|s: &mut State| s.theatre.toggle()),
        );
        let (glyph, label) = if theatre.muted {
            (&icons::MUTE, "Unmute")
        } else {
            (&icons::SOUND, "Mute")
        };
        bar = bar.child(
            outline("trailer-sound", glyph, label, ink())
                .on_press(|s: &mut State| s.theatre.toggle_sound()),
        );
    }
    for (i, trailer) in game.meta.trailers.iter().enumerate().take(6) {
        let url = trailer.stream.clone();
        let tint = if i == index {
            game.art.palette.accent()
        } else {
            muted()
        };
        let label = format!("Trailer {}", i + 1);
        bar = bar.child(
            outline(&label, &icons::FILM, &label, tint)
                .help(trailer.name.clone())
                .on_press(move |s: &mut State| s.theatre.start(i, &url)),
        );
    }
    if let Some(error) = &theatre.failed {
        let message = format!("Trailer unavailable: {error}");
        bar = bar.child(text(message).font(LABEL).color(muted()));
    }
    col().gap(10.0).child(screen).child(bar)
}

/// The still shown until a trailer is chosen.
fn poster(game: &Game, index: usize, loading: bool) -> El {
    let url = game.meta.trailers[index].stream.clone();
    let label = if loading {
        "Opening the stream…"
    } else {
        "Play trailer"
    };
    let p = game.art.palette;
    let mut still = el()
        .key("poster")
        .role("button")
        .label(label)
        .on_press(move |s: &mut State| s.theatre.start(index, &url));
    if let Some(pixels) = game.art.stills.get(index) {
        still = still.child(fill(picture(pixels)).opacity(0.6));
    }
    still.child(
        fill(col()).center().center_y().child(
            row()
                .h(52.0)
                .px(22.0)
                .gap(10.0)
                .radius(26.0)
                .center()
                .fill(p.accent())
                .child(icon(&icons::PLAY, 18.0).color(p.on_accent()))
                .child(text(label).font(STRONG).color(p.on_accent())),
        ),
    )
}
