//! The app itself: looks, storage, start-up, local API, diagnostics and updates.

use lapis_engine::EngineEvent;
use rune::{El, col, el, row, spacer, text};

use super::Section;
use crate::prefs::Prefs;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{section, toggle};

#[derive(Default)]
pub struct Store {}

pub fn hear(_: &mut State, _: &EngineEvent) {}

pub fn enter(_: &mut State, _: Section) {}

fn option(
    key: &'static str,
    title: &'static str,
    note: &'static str,
    on: bool,
    flip: fn(&mut Prefs),
) -> El {
    toggle(key, title, note, on, move |s| {
        flip(&mut s.prefs);
        s.prefs.save();
    })
}

fn shortcut(keys: &'static str, does: &'static str) -> El {
    row()
        .w_full()
        .py(8.0)
        .child(text(does).font(BODY).color(ink()))
        .child(spacer())
        .child(
            el().px(9.0)
                .py(4.0)
                .radius(7.0)
                .fill(surface())
                .border(1.0, edge())
                .child(text(keys).font(LABEL).color(muted())),
        )
}

pub fn appearance(s: &State, _: f32) -> El {
    let prefs = &s.prefs;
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
    col()
        .w_full()
        .gap(16.0)
        .child(looks)
        .child(window)
        .child(overlay)
        .child(keys)
}

pub fn storage(_: &State, _: f32) -> El {
    col()
}

pub fn system(_: &State, _: f32) -> El {
    col()
}

pub fn about(s: &State, _: f32) -> El {
    let about = match &s.live.closed {
        Some(reason) => format!("Only looking at your library for now. {reason}"),
        None => format!("Lapis {}", lapis_launcher_core::updates::CURRENT_VERSION),
    };
    section("About Lapis").child(text(about).font(BODY.lh(22.0)).color(muted()).wrap())
}
