//! The trailer player and screenshot grid.

use rune::{Color, El, SurfaceFit, col, el, icon, row, spacer, text};

use super::widgets::*;
use crate::areas::edit::{self, lightbox};
use crate::data::Game;
use crate::icons;
use crate::meta::Trailer;
use crate::state::State;
use crate::system;
use crate::theme::*;

pub fn view(s: &State, index: usize, game: &Game, room: f32, height: f32) -> El {
    let mut page = col().gap(18.0);
    if !game.meta.trailers.is_empty() {
        // The whole player fits the window once the header has scrolled away.
        let tallest = (height - 190.0).max(270.0) * 16.0 / 9.0;
        page = page.child(stage(s, index, game, room.min(960.0).min(tallest)));
    }
    let columns = ((room / 360.0) as usize).max(2);
    let width = (room - 14.0 * (columns - 1) as f32) / columns as f32;
    let mut grid = row().w_full().gap(14.0).flex_wrap();
    for i in 0..game.meta.screenshots.len() {
        // A place is kept for each while it loads, so that none jumps.
        let tile = match s.theatre.shots.get(&i) {
            Some(pixels) => picture(pixels),
            None => el().fill(veil(0.03)),
        };
        grid = grid.child(
            tile.key(format!("shot-{i}"))
                .role("button")
                .label(format!("Open screenshot {}", i + 1))
                .focusable(true)
                .size(width, width * 9.0 / 16.0)
                .radius(12.0)
                .hover_scale(1.015)
                .on_press(move |s: &mut State| lightbox::open(s, i)),
        );
    }
    if game.meta.trailers.is_empty() && game.meta.screenshots.is_empty() {
        page = page.child(
            text("There are no trailers or screenshots yet. Add your own, or refresh the game's details.")
                .font(BODY)
                .color(muted())
                .wrap(),
        );
    }
    let user = s.entity(index).map(|e| &e.user);
    let own = user.is_some_and(|u| u.screenshots.is_some() || u.trailers.is_some());
    let words = if own {
        "Your own list"
    } else {
        "From the store"
    };
    page.child(
        row()
            .w_full()
            .gap(12.0)
            .center_y()
            .child(text("Screenshots").font(HEADING).color(ink()))
            .child(
                text(words)
                    .font(LABEL)
                    .color(if own { blue() } else { muted() }),
            )
            .child(spacer())
            .child(
                outline("manage-media", &icons::EDIT, "Manage media", muted())
                    .on_press(move |s: &mut State| edit::go(s, index, edit::Part::Media)),
            ),
    )
    .child(grid)
}

/// Plays the trailer here, or opens it in the browser when it only has a format for that.
fn watch(s: &mut State, game: usize, at: usize) {
    let Some(trailer) = s.games.get(game).and_then(|g| g.meta.trailers.get(at)) else {
        return;
    };
    match trailer.playable().map(String::from) {
        Some(url) => s.theatre.start(at, &url),
        None => {
            if let Some(url) = &trailer.webm {
                system::open_url(url);
            }
        }
    }
}

/// The trailer's own addresses, for a player outside Lapis.
fn addresses(trailer: &Trailer) -> El {
    let mut line = row().gap(8.0).flex_wrap().center_y();
    line = line.child(text("Open in browser").font(LABEL).color(muted()));
    for (name, url) in trailer.streams() {
        let url = url.to_string();
        line = line.child(
            outline(&format!("trailer-{name}"), &icons::EXTERNAL, name, muted())
                .h(28.0)
                .on_press(move |_: &mut State| system::open_url(&url)),
        );
    }
    line
}

fn stage(s: &State, index: usize, game: &Game, width: f32) -> El {
    let theatre = &s.theatre;
    let height = width * 9.0 / 16.0;
    let now = theatre.trailer.min(game.meta.trailers.len() - 1);
    let screen = el()
        .key("stage")
        .size(width, height)
        .clip_rounded(14.0)
        .fill(Color::BLACK)
        .border(1.0, edge());
    let screen = match &theatre.picture {
        Some(player) => screen.child(fill(el()).video(player, SurfaceFit::Fit)),
        None => screen.child(fill(poster(game, index, now, theatre.loading))),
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
    for (i, trailer) in game.meta.trailers.iter().enumerate() {
        let tint = if i == now {
            game.art.palette.accent()
        } else {
            muted()
        };
        let label = format!("Trailer {}", i + 1);
        bar = bar.child(
            outline(&label, &icons::FILM, &label, tint)
                .help(trailer.name.clone())
                .on_press(move |s: &mut State| watch(s, index, i)),
        );
    }
    if let Some(error) = &theatre.failed {
        let message = format!("Trailer unavailable: {error}");
        bar = bar.child(text(message).font(LABEL).color(muted()));
    }
    let trailer = &game.meta.trailers[now];
    col()
        .gap(10.0)
        .child(screen)
        .child(bar)
        .child(text(trailer.name.clone()).font(STRONG).color(ink()).wrap())
        .child(addresses(trailer))
}

/// The still shown until a trailer is chosen.
fn poster(game: &Game, index: usize, at: usize, loading: bool) -> El {
    let here = game.meta.trailers[at].playable().is_some();
    let label = if loading {
        "Opening the stream…"
    } else if here {
        "Play trailer"
    } else {
        "Watch in your browser"
    };
    let p = game.art.palette;
    let mut still = el()
        .key("poster")
        .role("button")
        .label(label)
        .on_press(move |s: &mut State| watch(s, index, at));
    if let Some(pixels) = game.art.stills.get(at).and_then(Option::as_ref) {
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
