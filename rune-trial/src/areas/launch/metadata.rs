//! Asking the store again for a game's achievements and artwork.

use rune::El;

use super::shared::act;
use super::shared::{id_of, work_button};
use crate::icons;
use crate::state::State;

pub fn refresh_button(s: &State, index: usize) -> El {
    work_button(
        s,
        "metadata",
        &icons::REFRESH,
        "Refresh from the store",
        move |s| {
            refresh(s, index);
        },
    )
}

fn refresh(s: &mut State, index: usize) {
    let Some(id) = id_of(s, index) else { return };
    act(
        s,
        "metadata",
        "The store did not answer",
        move |b| async move { b.refresh_metadata(id, false).await.map(|_| ()) },
        |s, ()| {
            s.records.stale = true;
            s.toast("Up to date", "Achievements were read from the store again.");
        },
    );
}
