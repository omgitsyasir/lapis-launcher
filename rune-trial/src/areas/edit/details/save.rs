//! Saving the details form.

use super::super::draft::{Draft, Edit, Refused};
use super::super::{change, fresh, keep};
use super::{enter, typed};
use crate::state::State;

/// What came of a save.
enum Saved {
    Done(Box<lapis_engine::GameEntity>),
    Refused(Refused),
}

pub fn save(s: &mut State, game: usize) {
    let now = typed(s);
    let store = &mut s.areas.edit.details;
    store.refused = None;
    let (base, follow) = (store.base.clone(), store.follow.clone());
    // Seen here first, so that a slip shows at once.
    if let Some(entity) = s.entity(game) {
        let edit = Edit {
            base: &base,
            now: &now,
            follow: &follow,
        };
        if let Err(refused) = edit.over(entity) {
            s.areas.edit.details.refused = Some(refused);
            s.toast_bad("Not saved yet", "One of the fields needs another look.");
            return;
        }
    }
    let sent = now.clone();
    change(
        s,
        game,
        "details",
        |b, id| async move {
            let edit = Edit {
                base: &base,
                now: &now,
                follow: &follow,
            };
            let change = match edit.over(&fresh(&b, id).await?) {
                Ok(change) => change,
                Err(refused) => return Ok(Saved::Refused(refused)),
            };
            let mut saved = b.set_user_details(id, change.details).await?;
            if let Some(title) = change.title {
                saved = b.set_title(id, title).await?;
            }
            Ok(Saved::Done(Box::new(saved)))
        },
        move |s, open, answer| finished(s, open, &sent, answer),
    );
}

fn finished(s: &mut State, open: Option<usize>, sent: &Draft, answer: Result<Saved, String>) {
    match answer {
        Ok(Saved::Done(saved)) => {
            keep(s, *saved);
            // What was typed while the save ran is still to be saved.
            if let Some(game) = open.filter(|_| typed(s) == *sent) {
                s.areas.edit.details.filled = false;
                enter(s, game);
            }
            s.toast("Details saved", "");
        }
        Ok(Saved::Refused(refused)) => {
            s.areas.edit.details.refused = Some(refused);
            s.toast_bad("Not saved yet", "One of the fields needs another look.");
        }
        Err(why) => s.toast_bad("The details were not saved", why),
    }
}
