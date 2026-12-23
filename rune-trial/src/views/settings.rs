//! Settings: the trial's own choices, saved apart from the installed launcher.

use rune::{Color, El, ScrollSpec, Spring, col, el, row, spacer, text};

use super::widgets::*;
use crate::prefs::Prefs;
use crate::state::State;
use crate::theme::*;

const PAD: f32 = 28.0;

pub fn switch(on: bool) -> El {
    el().w(44.0)
        .h(24.0)
        .radius(12.0)
        .fill(if on { BLUE } else { Color::WHITE.alpha(0.1) })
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

fn option(
    key: &'static str,
    title: &'static str,
    note: &'static str,
    on: bool,
    flip: fn(&mut Prefs),
) -> El {
    row()
        .key(key)
        .role("switch")
        .label(title)
        .focusable(true)
        .w_full()
        .py(12.0)
        .gap(20.0)
        .center_y()
        .on_press(move |s: &mut State| {
            flip(&mut s.prefs);
            s.prefs.save();
        })
        .child(
            col()
                .grow(1.0)
                .shrink()
                .gap(6.0)
                .child(text(title).font(STRONG).color(TEXT))
                .child(text(note).font(LABEL).color(MUTED).wrap()),
        )
        .child(switch(on))
}

fn section(title: &'static str) -> El {
    panel()
        .w_full()
        .padding(20.0)
        .gap(4.0)
        .child(text(title).font(HEADING).color(TEXT))
}

fn shortcut(keys: &'static str, does: &'static str) -> El {
    row()
        .w_full()
        .py(8.0)
        .child(text(does).font(BODY).color(TEXT))
        .child(spacer())
        .child(
            el().px(9.0)
                .py(4.0)
                .radius(7.0)
                .fill(SURFACE)
                .border(1.0, LINE)
                .child(text(keys).font(LABEL).color(MUTED)),
        )
}

pub fn view(s: &State, width: f32) -> El {
    let prefs = &s.prefs;
    let room = (width - PAD * 2.0).min(760.0);
    let looks = section("Appearance")
        .child(option(
            "carousel",
            "Turn the featured card by itself",
            "Moves to the next game every six seconds and waits while the pointer is over it.",
            prefs.carousel,
            |p| p.carousel = !p.carousel,
        ))
        .child(option(
            "glow",
            "Artwork glow",
            "Lets the game's colours light the window behind it.",
            prefs.glow,
            |p| p.glow = !p.glow,
        ))
        .child(option(
            "motion",
            "Animations",
            "Animates even though Windows' animation effects may be off. Turn off to follow Windows.",
            prefs.motion,
            |p| p.motion = !p.motion,
        ));
    let window = section("Window").child(option(
        "tray",
        "Keep running in the tray",
        "Closing the window hides Lapis. Takes effect the next time it starts.",
        prefs.to_tray,
        |p| p.to_tray = !p.to_tray,
    ))
    .child(option(
        "low-power",
        "Low-power rendering",
        "Draws on the processor. On this kind of graphics card the usual renderer keeps a whole core busy while Lapis is idle. Takes effect the next time it starts.",
        prefs.low_power,
        |p| p.low_power = !p.low_power,
    ));
    let overlay = section("In-game HUD").child(option(
        "hud",
        "Show the Rune HUD while a game runs",
        if s.engine_hud() {
            "Lapis HUD is on and shows instead. Turn it off under Extensions to use this one."
        } else if crate::hud::built() {
            "Clock, session time, CPU, GPU and memory in a corner. Ctrl+Alt+H hides it."
        } else {
            "Build rune-trial/hud first; see its README."
        },
        prefs.hud,
        |p| p.hud = !p.hud,
    ));
    let keys = section("Shortcuts")
        .child(shortcut("Ctrl + K", "Search games"))
        .child(shortcut("F11", "Full screen"))
        .child(shortcut("Esc", "Close or go back"));
    let about = match &s.live.closed {
        Some(reason) => format!("Lapis in Rune, only looking at your library for now. {reason}"),
        None => "Lapis in Rune, on the same library and engine as your Lapis installation. Only one of the two can be open at a time.".into(),
    };
    let about =
        section("About this trial").child(text(about).font(BODY.lh(22.0)).color(MUTED).wrap());
    el().key("settings")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(
            col()
                .w_full()
                .px(PAD)
                .py(24.0)
                .gap(16.0)
                .child(text("Settings").font(TITLE).color(TEXT))
                .child(
                    col()
                        .w(room)
                        .gap(16.0)
                        .child(looks)
                        .child(window)
                        .child(overlay)
                        .child(keys)
                        .child(about),
                ),
        )
}
