//! Home: the featured card, recent games beside it, "Now playing" and a shelf.

use rune::{Color, El, ScrollSpec, Spring, Transition, col, el, row, spacer, text};

use super::widgets::*;
use crate::art::CARD;
use crate::carousel::SLIDES;
use crate::data::Game;
use crate::icons;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const STRIP: f32 = 86.0;

/// The page fills the window: the featured card grows with both its width and height.
pub fn view(s: &State, width: f32, height: f32) -> El {
    let room = width - PAD * 2.0;
    let ratio = CARD.1 as f32 / CARD.0 as f32;
    let beside = room >= 940.0;
    let share = if beside { room * 0.62 } else { room };
    // Leave the "Now playing" heading and a first row in view.
    let tallest = ((height - 290.0) / ratio).max(460.0);
    let card = share.min(tallest).min(1500.0).min(room);
    let mut top = row().w_full().gap(24.0).child(featured(s, card));
    if beside {
        top = top.child(recent(s, card * ratio + STRIP));
    }
    col()
        .key("home")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(24.0)
                .gap(20.0)
                .child(text("Home").font(TITLE).color(TEXT))
                .child(top)
                .child(text("Now playing").font(HEADING).color(TEXT))
                .child(now_playing(s, room))
                .child(text("Your library").font(HEADING).color(TEXT))
                .child(shelf(s, room)),
        )
}

fn featured(s: &State, width: f32) -> El {
    let Some(game) = s.games.get(s.focus) else {
        return el();
    };
    let index = s.focus;
    let p = game.art.palette;
    let height = width * CARD.1 as f32 / CARD.0 as f32;
    let mut dots = row()
        .pin(None, None, Some(12.0), Some(10.0))
        .h(16.0)
        .px(8.0)
        .gap(2.0)
        .radius(8.0)
        .center_y()
        .fill(Color::BLACK.alpha(0.55));
    for i in 0..s.games.len().min(SLIDES) {
        let on = i == index;
        dots = dots.child(
            el().key(format!("dot-{i}"))
                .role("button")
                .label(s.games[i].title.clone())
                .h(16.0)
                .px(3.0)
                .center()
                .on_press(move |s: &mut State| s.focus = i)
                .child(
                    el().h(6.0)
                        .animated_width(if on { 18.0 } else { 6.0 }, Spring::new(0.35, 0.2))
                        .radius(3.0)
                        .fill(if on {
                            p.accent()
                        } else {
                            Color::WHITE.alpha(0.3)
                        }),
                ),
        );
    }
    let art = el()
        .key("featured-art")
        .role("button")
        .label(game.title.clone())
        .size(width, height)
        .clip_rounded(13.0)
        .on_press(move |s: &mut State| s.open(index, "featured"))
        .child(
            slide(game, width, height)
                .key(format!("art-{}", game.id))
                .transition(Transition::opacity().combined(Transition::scale(1.05)))
                .transition_motion(Spring::new(0.6, 0.0), Spring::new(0.4, 0.0)),
        )
        .child(dots);
    let (glyph, label) = if game.installed {
        (&icons::PLAY, "Play")
    } else {
        (&icons::DOWNLOAD, "Install")
    };
    let main = action("feature-go", glyph, label, p)
        .on_press(move |s: &mut State, tx: &mut rune::Tx| s.play(index, tx));
    let favourite = s.prefs.favourites.contains(&game.id);
    let by = [game.developer.as_str(), game.year.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("  •  ");
    let state = if game.installed {
        "Installed"
    } else {
        "Not installed"
    };
    let strip = row()
        .w_full()
        .h(STRIP)
        .px(18.0)
        .gap(10.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(6.0)
                .child(
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(text(by).font(STRONG).color(TEXT).truncate())
                        .child(super::badges::marks(&game.meta)),
                )
                .child(
                    text(format!(
                        "{state}  •  {}  •  {}",
                        game.played(),
                        game.last_played()
                    ))
                    .font(LABEL)
                    .color(MUTED)
                    .truncate(),
                ),
        )
        .child(main)
        .child(
            outline("Details", &icons::INFO, "", TEXT)
                .on_press(move |s: &mut State| s.open(index, "featured")),
        )
        .child(
            outline(
                "Favourite",
                &icons::STAR,
                "",
                if favourite { p.accent() } else { MUTED },
            )
            .on_press(move |s: &mut State| s.toggle_favourite(index)),
        );
    panel()
        .w(width)
        .border(1.0, p.accent().alpha(0.45))
        .shadow(18.0, 60.0, p.accent().alpha(0.16))
        .on_hover_change(|s: &mut State, over, _| s.carousel.over_card = over)
        .child(art)
        .child(strip)
}

/// The capsule when Steam has a sharp one, else the hero with the game's logo over it.
fn slide(game: &Game, width: f32, height: f32) -> El {
    if let Some(feature) = &game.art.feature {
        return fill(picture(feature));
    }
    let mut slide = fill(el()).child(fill(picture(&game.art.hero)));
    if let Some((logo, ratio)) = &game.art.logo {
        let w = (width * 0.6).min(height * 0.5 * ratio);
        let h = w / ratio;
        slide = slide.child(
            el().pin(
                Some((width - w) / 2.0),
                Some((height - h) / 2.0),
                None,
                None,
            )
            .size(w, h)
            .pixels_fit(logo, rune::SurfaceFit::Fit),
        );
    }
    slide
}

fn recent(s: &State, height: f32) -> El {
    let fits = ((height - 20.0) / 68.0) as usize;
    let mut list = panel()
        .grow(1.0)
        .shrink()
        .h(height)
        .padding(10.0)
        .gap(4.0)
        .clip_rounded(14.0)
        .on_hover_change(|s: &mut State, over, _| s.carousel.over_list = over);
    for (i, game) in s.games.iter().enumerate().take(fits) {
        let on = i == s.focus;
        list = list.child(
            row()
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
                .fill(if on { ELEVATED } else { Color::TRANSPARENT })
                .hover(Color::WHITE.alpha(0.05))
                .press_scale(0.98)
                .on_hover(move |s: &mut State| s.focus = i)
                .on_press(move |s: &mut State| s.open(i, "recent"))
                .child(picture(&game.art.thumb).size(84.0, 48.0).radius(7.0))
                .child(describe(game, game.last_played())),
        );
    }
    list
}

fn describe(game: &Game, detail: String) -> El {
    col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(text(game.title.clone()).font(STRONG).color(TEXT).truncate())
        .child(text(detail).font(LABEL).color(MUTED).truncate())
}

/// Rows of recently played games, two abreast when there is room.
fn now_playing(s: &State, room: f32) -> El {
    let columns = if room >= 1300.0 { 2 } else { 1 };
    let played: Vec<_> = s
        .games
        .iter()
        .enumerate()
        .filter(|(_, g)| g.seconds > 0)
        .take(3 * columns)
        .collect();
    let item = (room - 26.0 - 8.0 * (columns - 1) as f32) / columns as f32;
    let mut list = panel().w_full().padding(12.0).gap(8.0);
    for (line, pair) in played.chunks(columns).enumerate() {
        let mut lane = row().key(format!("lane-{line}")).w_full().gap(8.0);
        for &(i, game) in pair {
            lane = lane.child(playing(i, game, item));
        }
        list = list.child(lane);
    }
    list
}

fn playing(i: usize, game: &Game, width: f32) -> El {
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
    row()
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
        .fill(SURFACE)
        .hover(Color::WHITE.alpha(0.04))
        .on_press(move |s: &mut State| s.open(i, "playing"))
        .child(picture(&game.art.thumb).size(70.0, 40.0).radius(7.0))
        .child(describe(game, detail))
        .child(spacer())
        .child(text("Open").font(BODY).color(MUTED))
}

/// One row of wide cards, as many as fit.
pub(super) fn shelf(s: &State, room: f32) -> El {
    let columns = (((room + 18.0) / 308.0) as usize).max(2);
    let card = (room - 18.0 * (columns - 1) as f32) / columns as f32;
    let mut line = row().w_full().gap(18.0);
    for index in (0..s.games.len()).take(columns) {
        line = line.child(game_card(s, index, "shelf", card, false));
    }
    line
}
