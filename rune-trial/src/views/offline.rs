//! The bar that stays while the library could not be opened.

use rune::{El, icon, row, text};

use super::controls::button;
use crate::icons;
use crate::state::State;
use crate::theme::*;

pub fn banner(s: &State) -> Option<El> {
    let why = s.live.closed.as_ref()?;
    // The pages still show what was read from the library's file.
    let said = if s.games.is_empty() {
        why.clone()
    } else {
        format!("{why} You see the library as it was last saved.")
    };
    Some(
        row()
            .key("offline")
            .role("alert")
            .label(said.clone())
            .w_full()
            .px(20.0)
            .py(9.0)
            .gap(12.0)
            .center_y()
            .fill(amber().alpha(0.13))
            .child(icon(&icons::WARNING, 15.0).color(amber()))
            .child(text(said).font(BODY).color(ink()).grow(1.0).shrink().wrap())
            .child(
                button("offline-retry", &icons::REFRESH, "Try again")
                    .h(32.0)
                    .on_press(State::reopen),
            ),
    )
}
