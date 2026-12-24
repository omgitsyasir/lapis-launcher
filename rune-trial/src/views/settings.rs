//! Settings: the list of its parts, and the one that is open.

use rune::{Color, El, ScrollSpec, Spring, col, el, row, text};

use crate::areas::Section;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;
const LIST_W: f32 = 190.0;

pub fn switch(on: bool) -> El {
    el().w(44.0)
        .h(24.0)
        .radius(12.0)
        .fill(if on { blue() } else { Color::WHITE.alpha(0.1) })
        .child(
            row()
                .h(24.0)
                .px(3.0)
                .center_y()
                .child(
                    el().h(1.0)
                        .animated_width(if on { 20.0 } else { 0.0 }, Spring::new(0.3, 0.2)),
                )
                .child(el().size(18.0, 18.0).radius(9.0).fill(Color::WHITE)),
        )
}

fn part(section: Section, name: &'static str, on: bool) -> El {
    row()
        .key(format!("settings-{name}"))
        .role("tab")
        .label(name)
        .focusable(true)
        .w_full()
        .h(38.0)
        .px(12.0)
        .radius(9.0)
        .center_y()
        .fill(if on {
            blue().alpha(0.14)
        } else {
            Color::TRANSPARENT
        })
        .hover(veil(0.05))
        .on_press(move |s: &mut State| section.enter(s))
        .child(
            text(name)
                .font(STRONG)
                .color(if on { blue() } else { ink() }),
        )
}

pub fn view(s: &State, width: f32) -> El {
    let room = (width - PAD * 3.0 - LIST_W).clamp(320.0, 860.0);
    let mut list = col().w(LIST_W).gap(3.0);
    for (section, name) in Section::ALL {
        list = list.child(part(section, name, section == s.section));
    }
    let shown = Section::ALL.iter().position(|(p, _)| *p == s.section);
    row()
        .w_full()
        .h_full()
        .px(PAD)
        .gap(PAD)
        .child(
            col()
                .h_full()
                .py(24.0)
                .gap(16.0)
                .child(text("Settings").font(TITLE).color(ink()))
                .child(list),
        )
        .child(
            el().key(format!("settings-part-{}", shown.unwrap_or(0)))
                .grow(1.0)
                .h_full()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(col().w(room).py(24.0).child(s.section.view(s, room))),
        )
}
