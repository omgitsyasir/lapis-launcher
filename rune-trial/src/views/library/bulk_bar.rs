//! What can be done to the chosen games, in the place of the header.

use rune::{El, row, spacer, text};

use super::PAD;
use super::filters::icon_button;
use crate::areas::library::{bulk, patch};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, field_enter};

pub fn view(s: &State) -> El {
    let count = s.areas.library.selected.len();
    let favourite = if bulk::all(s, |row| row.favourite) {
        "Remove from favourites"
    } else {
        "Add to favourites"
    };
    let pin = if bulk::all(s, |row| row.pinned) {
        "Unpin"
    } else {
        "Pin"
    };
    let hide = if bulk::all(s, |row| row.facts.hidden) {
        "Show in the library again"
    } else {
        "Hide"
    };
    row()
        .key("bulk-bar")
        .role("toolbar")
        .label("Chosen games")
        .w_full()
        .h(super::header::HEIGHT)
        .px(PAD)
        .gap(8.0)
        .center_y()
        .child(text(format!("{count} chosen")).font(STRONG).color(blue()))
        .child(
            icon_button(
                "bulk-all",
                &icons::CHECK,
                "Select every game shown (Ctrl+A)",
            )
            .on_press(bulk::everything),
        )
        .child(icon_button("bulk-favourite", &icons::STAR, favourite).on_press(bulk::favourite))
        .child(icon_button("bulk-pin", &icons::PIN, pin).on_press(bulk::pin))
        .child(icon_button("bulk-hide", &icons::HIDE, hide).on_press(bulk::hide))
        .child(
            icon_button(
                "bulk-refresh",
                &icons::REFRESH,
                "Refresh details from the store",
            )
            .on_press(|s: &mut State| {
                let chosen = bulk::chosen(s);
                bulk::refresh(s, chosen);
            }),
        )
        .child(field_enter(s, bulk::TAG_FIELD, "Add a tag", |s, _| bulk::tag(s)).w(140.0))
        .child(icon_button("bulk-tag", &icons::ADD, "Add the tag").on_press(bulk::tag))
        .child(spacer())
        .child(button("bulk-install", &icons::DOWNLOAD, "Install").on_press(bulk::install))
        .child(button("bulk-steamless", &icons::MOD, "Steamless").on_press(patch::open_chosen))
        .child(button("bulk-uninstall", &icons::TRASH, "Uninstall").on_press(bulk::uninstall))
        .child(icon_button("bulk-clear", &icons::CLOSE, "Choose none (Esc)").on_press(bulk::clear))
}
