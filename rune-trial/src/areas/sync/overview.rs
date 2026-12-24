//! The first card of the sync settings: how it stands, and one button.

use rune::{El, Icon, col, el, icon, row, text};

use super::light::{Light, look};
use super::words::count;
use super::{Store, remotes, setup};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note, primary, section};

const BY_ITSELF: &str = "Lapis syncs by itself: when it starts, a few seconds after something changes, after each game, and every 15 minutes.";

/// A button that rests while something is under way.
pub fn resting(control: El, busy: bool) -> El {
    if busy {
        control.disabled(true).opacity(0.45)
    } else {
        control
    }
}

pub fn badge(glyph: &'static Icon, color: rune::Color, size: f32) -> El {
    el().size(size, size)
        .radius(size * 0.27)
        .center()
        .fill(color.alpha(0.13))
        .child(icon(glyph, size * 0.5).color(color))
}

fn detail(store: &Store) -> String {
    let Some(status) = &store.status else {
        return store.trouble.clone().unwrap_or_default();
    };
    if status.remotes.is_empty() {
        return "Your games, playtime and saves are only on this computer.".into();
    }
    let mut parts = vec![count(status.remotes.len(), "remote")];
    match status.pending_ops {
        0 => parts.push("nothing waiting to be sent".into()),
        n => parts.push(count(n as usize, "change") + " waiting to be sent"),
    }
    if status.missing_blobs > 0 {
        parts.push(count(status.missing_blobs as usize, "save file") + " still to fetch");
    }
    parts.join("  ·  ")
}

pub fn view(s: &State) -> El {
    let store = &s.areas.sync;
    let light = store.light();
    let (glyph, color) = look(s);
    let act = match light {
        Light::Off => {
            primary("sync-add-first", "Connect storage").on_press(|s: &mut State| setup::add(s))
        }
        Light::Unknown => el(),
        _ => resting(
            button(
                "sync-now",
                &icons::REFRESH,
                if store.syncing() {
                    "Syncing…"
                } else {
                    "Sync now"
                },
            ),
            store.syncing(),
        )
        .on_press(|s: &mut State| remotes::sync_now(s, None)),
    };
    let words = col()
        .grow(1.0)
        .shrink()
        .gap(5.0)
        .child(text(store.headline()).font(HEADING).color(ink()).wrap())
        .child(text(detail(store)).font(BODY).color(muted()).wrap());
    let mut card = section("Sync").gap(14.0).child(
        row()
            .w_full()
            .gap(16.0)
            .center_y()
            .child(badge(glyph, color, 46.0))
            .child(words)
            .child(act),
    );
    if let Some(why) = store.trouble.as_ref().filter(|_| store.status.is_some()) {
        card = card.child(
            text(format!("This may be out of date. {why}"))
                .font(LABEL)
                .color(amber())
                .wrap(),
        );
    }
    if light != Light::Off && light != Light::Unknown {
        card = card.child(note(BY_ITSELF));
    }
    card
}
