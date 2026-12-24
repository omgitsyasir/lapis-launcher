//! The Uninstall part: choose what goes, see exactly what that deletes, then confirm.

use lapis_domain::{GameEntity, UninstallPlan};
use lapis_engine::InstallOrigin;
use lapis_launcher_core::error::engine_error;
use lapis_launcher_core::uninstall_options::UninstallChoice;

use super::{change, fresh, open_game, removal_plan as plan, size};
use crate::state::State;

#[derive(Default)]
pub struct Store {
    pub(super) choice: UninstallChoice,
    /// The plan of exactly this choice; `None` while it is being made.
    pub(super) plan: Option<Result<UninstallPlan, String>>,
    /// Counts the plans asked for: only the newest answer is shown.
    asked: u64,
}

/// Files go, everything a player would miss stays.
pub(super) fn keep_saves() -> UninstallChoice {
    UninstallChoice {
        files: true,
        ..UninstallChoice::default()
    }
}

pub(super) fn everything(entity: &GameEntity) -> UninstallChoice {
    UninstallChoice {
        files: entity.install_dir.is_some(),
        saves: true,
        snapshots: true,
        media: true,
        remove_record: true,
        // A folder the player added by hand is only deleted when they tick it themselves.
        allow_adopted: false,
    }
}

pub(super) fn record_only() -> UninstallChoice {
    UninstallChoice {
        remove_record: true,
        ..UninstallChoice::default()
    }
}

pub(super) fn adopted(entity: &GameEntity) -> bool {
    entity.install_dir.is_some() && entity.install_origin == InstallOrigin::Adopted
}

/// Whether the choice would delete a folder the player added without them having allowed it.
pub(super) fn forbidden(entity: &GameEntity, choice: &UninstallChoice) -> bool {
    adopted(entity) && choice.files && !choice.allow_adopted
}

pub fn enter(s: &mut State, game: usize) {
    let Some(entity) = s.entity(game) else { return };
    if s.areas.edit.removal.asked == 0 {
        let files = entity.install_dir.is_some();
        s.areas.edit.removal.choice = if files { keep_saves() } else { record_only() };
    }
    ask_plan(s, game);
}

/// Works the plan out again. The old one is gone at once, so nothing can be confirmed that
/// is not on the page.
pub(super) fn ask_plan(s: &mut State, game: usize) {
    let Some(id) = s.entity(game).map(|e| e.id) else {
        return;
    };
    let store = &mut s.areas.edit.removal;
    store.plan = None;
    store.asked += 1;
    let (asked, choice) = (store.asked, store.choice.clone());
    s.ask(
        move |b| async move { b.uninstall_plan(id, choice).await },
        move |s, answer| {
            let here = open_game(s)
                .and_then(|g| s.entity(g))
                .is_some_and(|e| e.id == id);
            let store = &mut s.areas.edit.removal;
            if here && store.asked == asked {
                store.plan = Some(answer);
            }
        },
    );
}

pub(super) fn choose(s: &mut State, game: usize, choice: UninstallChoice) {
    s.areas.edit.removal.choice = choice;
    ask_plan(s, game);
}

/// Refused while the game runs, also when it started after the page was drawn.
pub(super) fn running(s: &State, game: usize) -> bool {
    let live = s.games.get(game).is_some_and(|g| s.run(g).is_some());
    live || s.entity(game).is_some_and(|e| e.state.is_running())
}

pub(super) fn ask(s: &mut State, game: usize) {
    if running(s, game) {
        s.toast_bad("The game is running", "Close it first, then uninstall it.");
        return;
    }
    let store = &s.areas.edit.removal;
    let Some(Ok(now)) = &store.plan else { return };
    let (choice, agreed) = (store.choice.clone(), now.clone());
    if s.entity(game).is_none_or(|e| forbidden(e, &choice)) {
        return;
    }
    let Some(title) = s.entity(game).map(|e| e.title.clone()) else {
        return;
    };
    let verb = if choice.files { "Uninstall" } else { "Remove" };
    let (words, yes) = (
        plan::sentence(&agreed),
        if agreed.items.is_empty() {
            verb
        } else {
            "Delete"
        },
    );
    s.confirm(format!("{verb} {title}?"), words, yes, true, move |s| {
        uninstall(s, game, choice, agreed);
    });
}

/// Whether both would delete the same things. Sizes may drift; what goes may not.
fn same(a: &UninstallPlan, b: &UninstallPlan) -> bool {
    let paths = |p: &UninstallPlan| {
        let mut paths: Vec<_> = p.items.iter().map(|i| (i.path.clone(), i.folder)).collect();
        paths.sort();
        paths
    };
    paths(a) == paths(b) && a.remove_record == b.remove_record
}

fn uninstall(s: &mut State, game: usize, choice: UninstallChoice, agreed: UninstallPlan) {
    if running(s, game) {
        s.toast_bad("The game is running", "Close it first, then uninstall it.");
        return;
    }
    let title = s.entity(game).map(|e| e.title.clone()).unwrap_or_default();
    change(
        s,
        game,
        "uninstall",
        |b, id| async move {
            if fresh(&b, id).await?.state.is_running() {
                return Err(engine_error("game.running", "Close the game first."));
            }
            // Only what was on the page may go.
            if !same(&agreed, &b.uninstall_plan(id, choice.clone()).await?) {
                let words = "What would be deleted changed since you looked. Read the list again.";
                return Err(engine_error("uninstall.changed", words));
            }
            b.uninstall_game(id, choice).await
        },
        move |s, open, answer| {
            match answer {
                Ok(done) => {
                    let freed: u64 = done.removed.iter().map(|i| i.bytes).sum();
                    let mut words = match freed {
                        0 => String::new(),
                        bytes => format!("{} freed. ", size(bytes)),
                    };
                    if !done.kept.is_empty() {
                        words += &format!("{} kept. ", done.kept.len());
                    }
                    if done.safety_save_id.is_some() {
                        words += "Your saves were recorded first.";
                    }
                    let verb = if done.record_removed {
                        "removed"
                    } else {
                        "uninstalled"
                    };
                    s.toast(format!("{title} {verb}"), words.trim().to_string());
                    // Also takes the page away from a game that is gone.
                    s.reload_library();
                    if done.record_removed {
                        s.entities.remove(&done.game_id.to_string());
                        return;
                    }
                }
                Err(why) => s.toast_bad(format!("{title} was not removed"), why),
            }
            if let Some(game) = open {
                ask_plan(s, game);
            }
        },
    );
}

#[cfg(test)]
pub fn planned(s: &State) -> bool {
    matches!(s.areas.edit.removal.plan, Some(Ok(_)))
}
