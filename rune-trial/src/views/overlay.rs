//! The Ctrl+K palette and the launch toast.

use rune::{
    Color, El, Key, KeyEvent, Spring, Transition, Tx, col, el, row, spacer, text, text_input,
};

use super::widgets::*;
use crate::state::State;
use crate::theme::*;

pub fn palette(s: &State) -> El {
    let results = s.palette_results();
    let field = text_input(&s.palette_query, HEADING.lh(26.0))
        .key("palette-input")
        .label("Find a game")
        .single_line()
        .w_full()
        .color(TEXT)
        .placeholder("Find a game…", MUTED)
        .on_edit(|s: &mut State| {
            s.palette_pick = 0;
            &mut s.palette_query
        })
        .on_input_key(|s: &mut State, event: &KeyEvent, _: &mut Tx| {
            let results = s.palette_results();
            let count = results.len().max(1);
            match event.key {
                Key::Down => s.palette_pick = (s.palette_pick + 1) % count,
                Key::Up => s.palette_pick = (s.palette_pick + count - 1) % count,
                Key::Enter => {
                    if let Some(&game) = results.get(s.palette_pick) {
                        s.open(game, "palette");
                    }
                }
                Key::Escape => s.palette_open = false,
                _ => return false,
            }
            true
        });
    let mut panel = col()
        .key("palette-panel")
        .role("dialog")
        .label("Find a game")
        .modal(true, |s: &mut State| s.palette_open = false)
        .w(560.0)
        .padding(14.0)
        .gap(4.0)
        .radius(24.0)
        .fill(Color::srgba_u8(18, 18, 30, 215))
        .border(1.0, LINE)
        .backdrop_blur(40.0)
        .shadow(30.0, 80.0, Color::BLACK.alpha(0.6))
        .transition(
            Transition::scale(0.94)
                .combined(Transition::offset(0.0, -14.0))
                .combined(Transition::opacity()),
        )
        .transition_motion(Spring::new(0.35, 0.2), Spring::new(0.18, 0.0))
        .child(row().w_full().px(10.0).py(10.0).child(field));
    for (position, &index) in results.iter().enumerate() {
        let game = &s.games[index];
        let on = position == s.palette_pick;
        panel = panel.child(
            row()
                .key(format!("result-{index}"))
                .role("button")
                .label(game.title.clone())
                .w_full()
                .h(56.0)
                .px(10.0)
                .gap(14.0)
                .radius(14.0)
                .center_y()
                .fill(if on {
                    game.art.palette.accent().alpha(0.22)
                } else {
                    Color::TRANSPARENT
                })
                .on_hover(move |s: &mut State| s.palette_pick = position)
                .on_press(move |s: &mut State| s.open(index, "palette"))
                .child(picture(&game.art.thumb).size(70.0, 40.0).radius(6.0))
                .child(text(game.title.clone()).font(STRONG).color(TEXT))
                .child(spacer())
                .child(text(game.genres.clone()).font(LABEL).color(MUTED)),
        );
    }
    fill(el())
        .key("palette-scrim")
        .fill(Color::BLACK.alpha(0.5))
        .transition(Transition::opacity())
        .child(col().w_full().py(90.0).center_y().child(panel))
}

pub fn toast(s: &State) -> Option<El> {
    let launch = s.launch.as_ref()?;
    let game = s.games.get(launch.game)?;
    let p = game.art.palette;
    let done = launch.progress >= 1.0;
    let verb = match (game.installed, done) {
        (true, false) => "Launching",
        (true, true) => "Running",
        (false, false) => "Installing",
        (false, true) => "Finished",
    };
    Some(
        row()
            .key("toast")
            .role("status")
            .pin(None, None, Some(24.0), Some(24.0))
            .w(340.0)
            .padding(12.0)
            .gap(14.0)
            .radius(20.0)
            .fill(Color::srgba_u8(18, 18, 30, 225))
            .border(1.0, p.accent().alpha(0.4))
            .backdrop_blur(30.0)
            .shadow(16.0, 50.0, p.accent().alpha(0.35))
            .transition(Transition::offset(0.0, 40.0).combined(Transition::opacity()))
            .transition_motion(Spring::new(0.45, 0.3), Spring::new(0.3, 0.0))
            .child(picture(&game.art.thumb).size(84.0, 48.0).radius(10.0))
            .child(
                col()
                    .grow(1.0)
                    .gap(7.0)
                    .justify_center()
                    .child(
                        text(format!("{verb} {}", game.title))
                            .font(STRONG)
                            .color(TEXT)
                            .truncate(),
                    )
                    .child(text("Simulated in this trial").font(LABEL).color(MUTED))
                    .child(
                        el().w(206.0).h(5.0).radius(2.5).fill(LINE).child(
                            el().w((206.0 * launch.progress).max(5.0))
                                .h(5.0)
                                .radius(2.5)
                                .fill(p.accent()),
                        ),
                    ),
            ),
    )
}
