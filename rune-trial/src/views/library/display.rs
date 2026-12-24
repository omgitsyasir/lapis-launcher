//! How large the games are drawn and how the banner rows look.

use rune::{Drag, El, Tx, el, row, text};

use super::PAD;
use crate::areas::library::choose;
use crate::logic::filter::LibraryViewMode;
use crate::logic::prefs::{POSTER_SCALE_MAX, POSTER_SCALE_MIN};
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{chip, choice};

const TRACK: f32 = 150.0;
const STEP: f32 = 0.05;

fn named(name: &'static str, control: El) -> El {
    row()
        .gap(9.0)
        .center_y()
        .child(text(name).font(LABEL).color(muted()))
        .child(control)
}

pub fn view(s: &State) -> El {
    let mut line = row()
        .key("display")
        .w_full()
        .px(PAD)
        .gap(22.0)
        .center_y()
        .flex_wrap();
    if s.view_mode() != LibraryViewMode::List {
        line = line.child(named("Size", size(s)));
    }
    if s.view_mode() == LibraryViewMode::Steam {
        line = line
            .child(named(
                "Rows",
                choice(
                    "banner-rows",
                    &[
                        ("compact", "Compact"),
                        ("normal", "Normal"),
                        ("tall", "Tall"),
                    ],
                    &s.ui.library_banner_density,
                    |s, value| {
                        s.ui.library_banner_density = value.into();
                        s.save_ui();
                    },
                ),
            ))
            .child(named(
                "Picture",
                choice(
                    "banner-art",
                    &[
                        ("header", "Capsule"),
                        ("hero", "Backdrop"),
                        ("poster", "Poster"),
                    ],
                    &s.ui.library_banner_art,
                    |s, value| {
                        s.ui.library_banner_art = value.into();
                        s.save_ui();
                    },
                ),
            ))
            .child(named(
                "Pointer over a row",
                choice(
                    "banner-hover",
                    &[
                        ("lift", "Highlight"),
                        ("expand", "Enlarge picture"),
                        ("none", "Nothing"),
                    ],
                    &s.ui.library_banner_hover,
                    |s, value| {
                        s.ui.library_banner_hover = value.into();
                        s.save_ui();
                    },
                ),
            ))
            .child(
                chip("banner-badges", "Badges", s.ui.library_banner_badges).on_press(
                    |s: &mut State| {
                        s.ui.library_banner_badges = !s.ui.library_banner_badges;
                        s.save_ui();
                    },
                ),
            );
    } else if s.view_mode() == LibraryViewMode::List {
        line = line.child(
            text("The list has one size. Posters, cards and banners can grow.")
                .font(LABEL)
                .color(muted()),
        );
    }
    line.child(el().w_full().h(2.0))
}

/// A slider that also takes the arrow keys. The choice is saved when the drag ends.
pub fn size(s: &State) -> El {
    let span = POSTER_SCALE_MAX - POSTER_SCALE_MIN;
    let share = (s.ui.poster_scale - POSTER_SCALE_MIN) / span;
    let bar = el()
        .key("card-size")
        .role("slider")
        .label("Card size")
        .focusable(true)
        .range_value(
            (s.ui.poster_scale * 100.0).round().into(),
            (POSTER_SCALE_MIN * 100.0).into(),
            (POSTER_SCALE_MAX * 100.0).into(),
        )
        .size(TRACK, 24.0)
        .on_drag(move |s: &mut State, drag: &mut Drag, _: &mut Tx| {
            choose::scale(
                s,
                POSTER_SCALE_MIN + (drag.x / TRACK).clamp(0.0, 1.0) * span,
            );
            if drag.phase == rune::Phase::Up {
                s.save_ui();
            }
        })
        .on_step(|s: &mut State, steps, _: &mut Tx| {
            choose::scale(s, s.ui.poster_scale + steps as f32 * STEP);
            s.save_ui();
        })
        .child(
            el().pin(Some(0.0), Some(10.0), Some(0.0), None)
                .h(4.0)
                .radius(2.0)
                .fill(veil(0.12)),
        )
        .child(
            el().pin(Some(0.0), Some(10.0), None, None)
                .size((TRACK * share).max(2.0), 4.0)
                .radius(2.0)
                .fill(blue()),
        )
        .child(
            el().pin(Some(share * (TRACK - 16.0)), Some(4.0), None, None)
                .size(16.0, 16.0)
                .radius(8.0)
                .fill(rune::Color::WHITE),
        );
    row().gap(10.0).center_y().child(bar).child(
        text(format!("{:.0}%", s.ui.poster_scale * 100.0))
            .font(LABEL)
            .color(muted())
            .w(36.0),
    )
}
