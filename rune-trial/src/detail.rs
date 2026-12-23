//! One game's page: full-bleed art, title, actions and facts.

use rune::{Color, El, ScrollSpec, col, el, row, text};

use crate::state::{State, picture};
use crate::theme::*;
use crate::ui::{button, shade};

pub fn view(s: &State, index: usize) -> El {
    let Some(game) = s.games.get(index) else {
        return el();
    };
    let hero = el()
        .w_full()
        .h(380.0)
        .child(picture(&game.hero).pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        .child(shade(BG.alpha(0.0), BG))
        .child(
            button("back", "← Library", Color::BLACK.alpha(0.35))
                .backdrop_blur(18.0)
                .pin(Some(32.0), Some(20.0), None, None)
                .on_press(|s: &mut State| s.open = None),
        )
        .child(
            col()
                .pin(Some(32.0), None, Some(32.0), Some(12.0))
                .gap(6.0)
                .child(text(game.title.clone()).font(DISPLAY).color(TEXT))
                .child(
                    text(game.developer.clone())
                        .font(BODY)
                        .color(TEXT.alpha(0.75)),
                ),
        );
    let primary = if game.installed {
        "▶  Play"
    } else {
        "Install"
    };
    let actions = row()
        .gap(16.0)
        .center_y()
        .child(
            button("primary", primary, ACCENT)
                .h(44.0)
                .px(36.0)
                .shadow(8.0, 24.0, ACCENT.alpha(0.35))
                .on_press(|s: &mut State| s.notice = true),
        )
        .child(
            text(if s.notice {
                "Not wired up in this trial."
            } else {
                ""
            })
            .font(LABEL)
            .color(MUTED),
        );
    let size = game
        .size_gb
        .map_or_else(|| "Unknown".into(), |gb| format!("{gb:.1} GB"));
    let fact = |label: &'static str, value: String| {
        col()
            .gap(4.0)
            .padding(16.0)
            .w(200.0)
            .radius(14.0)
            .fill(SURFACE)
            .child(text(label).font(LABEL).color(MUTED))
            .child(text(value).font(HEADING).color(TEXT))
    };
    let status = if game.installed {
        "Installed"
    } else {
        "Not installed"
    };
    col()
        .key("detail-scroll")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(hero)
        .child(
            col()
                .px(32.0)
                .py(20.0)
                .gap(24.0)
                .child(actions)
                .child(
                    row()
                        .gap(12.0)
                        .child(fact("STATUS", status.into()))
                        .child(fact("ON DISK", size)),
                )
                .child(text(game.genres.clone()).font(LABEL).color(ACCENT))
                .child(
                    text(game.description.clone())
                        .font(BODY.lh(21.0))
                        .color(MUTED)
                        .w_full()
                        .max_w(640.0)
                        .wrap(),
                ),
        )
}
