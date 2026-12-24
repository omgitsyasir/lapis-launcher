//! The large card that shows one game after another.

use rune::{Color, El, Spring, Transition, col, el, icon, row, text};

use super::STRIP;
use crate::areas::library::{front::front, menu};
use crate::art::CARD;
use crate::carousel;
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::widgets::*;

pub fn view(s: &State, width: f32) -> El {
    let slides = front(s);
    let shows = |i: &usize| slides.all.binary_search(i).is_ok();
    // The game looked at last, or the first slide when that one is hidden or gone.
    let chosen = Some(s.focus)
        .filter(shows)
        .or_else(|| slides.featured.first().copied());
    let Some(index) = chosen else {
        return el();
    };
    let game = &s.games[index];
    let p = game.art.palette;
    let height = width * CARD.1 as f32 / CARD.0 as f32;
    let mut art = el()
        .key("featured-art")
        .role("button")
        .label(game.title.clone())
        .size(width, height)
        .clip_rounded(13.0)
        .hover_group()
        .on_press(move |s: &mut State| s.open(index, "featured"))
        .child(
            crate::views::slide::view(game, width, height)
                .key(format!("art-{}", game.id))
                .transition(Transition::opacity().combined(Transition::scale(1.05)))
                .transition_motion(Spring::new(0.6, 0.0), Spring::new(0.4, 0.0)),
        );
    if slides.featured.len() > 1 {
        art = art
            .child(dots(s, index, &slides.featured))
            .child(turn("Previous game", -1).pin(Some(12.0), Some(height / 2.0 - 19.0), None, None))
            .child(turn("Next game", 1).pin(None, Some(height / 2.0 - 19.0), Some(12.0), None));
    }
    let card = panel()
        .w(width)
        .border(1.0, p.accent().alpha(0.45))
        .shadow(18.0, 60.0, p.accent().alpha(0.16))
        .on_hover_change(|s: &mut State, over, _| s.carousel.over_card = over)
        .child(art)
        .child(strip(s, index));
    menu::on(card, index)
}

fn turn(name: &'static str, steps: isize) -> El {
    let glyph = if steps < 0 {
        &icons::BACK
    } else {
        &icons::FORWARD
    };
    el().key(name)
        .role("button")
        .label(name)
        .focusable(true)
        .size(38.0, 38.0)
        .radius(19.0)
        .center()
        .fill(Color::BLACK.alpha(0.55))
        .hover(Color::WHITE.alpha(0.12))
        .group_opacity(0.0, 1.0)
        .on_press(move |s: &mut State| carousel::step(s, steps))
        .child(icon(glyph, 16.0).color(Color::WHITE))
}

fn dots(s: &State, index: usize, slides: &[usize]) -> El {
    let accent = s.games[index].art.palette.accent();
    let mut dots = row()
        .pin(None, None, Some(12.0), Some(10.0))
        .h(16.0)
        .px(8.0)
        .gap(2.0)
        .radius(8.0)
        .center_y()
        .fill(Color::BLACK.alpha(0.55));
    for &i in slides {
        let on = i == index;
        dots = dots.child(
            el().key(format!("dot-{i}"))
                .role("button")
                .label(s.games[i].title.clone())
                .h(16.0)
                .px(3.0)
                .center()
                .on_press(move |s: &mut State| carousel::choose(s, i))
                .child(
                    el().h(6.0)
                        .animated_width(if on { 18.0 } else { 6.0 }, Spring::new(0.35, 0.2))
                        .radius(3.0)
                        .fill(if on { accent } else { Color::WHITE.alpha(0.3) }),
                ),
        );
    }
    dots
}

fn strip(s: &State, index: usize) -> El {
    let game = &s.games[index];
    let p = game.art.palette;
    let by = [game.developer.as_str(), game.year.as_str()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("  •  ");
    let state = if game.installed {
        "Installed"
    } else if crate::views::primary::unready(s, game) {
        "Needs setting up"
    } else {
        "Not installed"
    };
    let favourite = if s.favourite(index) {
        p.accent()
    } else {
        muted()
    };
    row()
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
                .children((!by.is_empty()).then(|| {
                    row()
                        .gap(10.0)
                        .center_y()
                        .child(text(by).font(STRONG).color(ink()).truncate())
                        .child(crate::views::badges::marks(&game.meta))
                }))
                .child(
                    text(format!(
                        "{state}  •  {}  •  {}",
                        game.played(),
                        game.last_played()
                    ))
                    .font(LABEL)
                    .color(muted())
                    .truncate(),
                ),
        )
        .child(crate::views::primary::button(s, index, "feature-go"))
        .child(
            outline("Details", &icons::INFO, "", ink())
                .on_press(move |s: &mut State| s.open(index, "featured")),
        )
        .child(
            outline("Favourite", &icons::STAR, "", favourite)
                .on_press(move |s: &mut State| s.toggle_favourite(index)),
        )
}
