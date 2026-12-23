//! Platform marks and the status pills that carry icons.

use rune::{Color, El, Icon, el, icon, row, text};

use crate::icons;
use crate::meta::Meta;
use crate::theme::*;

/// A row of small platform and compatibility marks.
pub fn marks(meta: &Meta) -> El {
    let deck = meta.deck.as_deref() == Some("verified");
    let shown = [
        (meta.windows, &icons::WINDOWS, "Windows"),
        (meta.mac, &icons::APPLE, "macOS"),
        (meta.linux, &icons::LINUX, "Linux"),
        (deck, &icons::STEAM_DECK, "Steam Deck Verified"),
        (meta.controller, &icons::CONTROLLER, "Controller support"),
    ];
    let mut line = row().gap(7.0).center_y();
    for (on, glyph, name) in shown {
        if on {
            line = line.child(
                el().key(name)
                    .label(name)
                    .help(name)
                    .child(icon(glyph, 13.0).color(MUTED)),
            );
        }
    }
    line
}

pub fn pill(glyph: &'static Icon, label: impl Into<String>, color: Color) -> El {
    let label: String = label.into();
    row()
        .h(28.0)
        .px(10.0)
        .gap(7.0)
        .radius(8.0)
        .center()
        .fill(color.alpha(0.09))
        .border(1.0, color.alpha(0.22))
        .child(icon(glyph, 14.0).color(color))
        .child(text(label).font(LABEL).color(color))
}

/// Store, platform, Deck, controller and sync, for the game page.
pub fn all(meta: &Meta, drive: bool) -> El {
    let mut line = row().w_full().gap(8.0).flex_wrap();
    if meta.steam {
        line = line.child(pill(&icons::STEAM, "Steam", TEXT));
    }
    if meta.windows {
        line = line.child(pill(&icons::WINDOWS, "Windows", TEXT));
    }
    if meta.mac {
        line = line.child(pill(&icons::APPLE, "macOS", TEXT));
    }
    if meta.linux {
        line = line.child(pill(&icons::LINUX, "Linux", TEXT));
    }
    if let Some(level) = &meta.deck {
        let color = if level == "verified" { GREEN } else { MUTED };
        line = line.child(pill(&icons::STEAM_DECK, format!("Deck {level}"), color));
    }
    if meta.controller {
        line = line.child(pill(&icons::CONTROLLER, "Controller", TEXT));
    }
    line.child(if drive {
        pill(&icons::GOOGLE_DRIVE, "Google Drive", BLUE)
    } else {
        pill(&icons::CLOUD, "Not synced", MUTED)
    })
}
