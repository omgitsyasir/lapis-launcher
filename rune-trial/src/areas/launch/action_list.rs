//! Changing the list of a game's launch options.

use lapis_domain::{LaunchAction, assign_action_ids};
use lapis_engine::{EngineError, GameEntity};
use lapis_launcher_core::{Backend, engine_error};
use uuid::Uuid;

use super::{load, shared::*};
use crate::state::State;

/// One change to the list. Options are named by id, since the list may have changed since
/// it was drawn.
#[derive(Debug, Clone)]
pub enum Change {
    /// With an id it replaces that option, without one it is new.
    Put(Box<LaunchAction>),
    Remove(String),
    Usual(String),
    /// One place up or down.
    Move(String, bool),
}

/// Exactly one option is the usual one, and every option has an id.
fn settle(list: &mut [LaunchAction], usual: Option<usize>) {
    let marked = list.iter().position(|a| a.is_primary);
    let usual = usual.or(marked).unwrap_or(0);
    for (at, action) in list.iter_mut().enumerate() {
        action.is_primary = at == usual;
    }
    assign_action_ids(list);
}

pub fn apply(
    mut list: Vec<LaunchAction>,
    change: Change,
) -> Result<Vec<LaunchAction>, &'static str> {
    const GONE: &str = "This option is no longer there. Look at the list again.";
    // Old records may lack ids, and everything below goes by them.
    assign_action_ids(&mut list);
    let find = |list: &[LaunchAction], id: &str| {
        let at = list.iter().position(|a| a.id == id);
        at.ok_or(GONE)
    };
    let mut usual = None;
    match change {
        Change::Put(action) if action.id.is_empty() => {
            if action.is_primary {
                usual = Some(list.len());
            }
            list.push(*action);
        }
        Change::Put(action) => {
            let at = find(&list, &action.id)?;
            if action.is_primary {
                usual = Some(at);
            }
            list[at] = *action;
        }
        Change::Remove(id) => {
            if list.len() == 1 {
                return Err("A game needs at least one way to start. Edit this one instead.");
            }
            let at = find(&list, &id)?;
            list.remove(at);
        }
        Change::Usual(id) => usual = Some(find(&list, &id)?),
        Change::Move(id, up) => {
            let at = find(&list, &id)?;
            let to = if up { at.checked_sub(1) } else { Some(at + 1) };
            if let Some(to) = to.filter(|to| *to < list.len()) {
                list.swap(at, to);
            }
        }
    }
    settle(&mut list, usual);
    Ok(list)
}

/// Changes the list as the engine has it now, so nothing another device added is lost.
async fn change(backend: Backend, id: Uuid, change: Change) -> Result<GameEntity, EngineError> {
    let game = load::game(&backend, id).await?;
    let list = apply(game.actions, change).map_err(|why| engine_error("actions.changed", why))?;
    backend.set_game_actions(id, list).await
}

pub fn save(s: &mut State, wanted: Change, then: impl FnOnce(&mut State) + Send + 'static) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "actions",
        "The launch options were not changed",
        move |b| change(b, id, wanted),
        move |s, game| {
            keep(s, game);
            then(s);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Vec<LaunchAction> {
        let mut list = vec![
            LaunchAction::primary("Play", "game.exe"),
            LaunchAction {
                name: "Editor".into(),
                executable: "editor.exe".into(),
                pending: true,
                branch: Some("beta".into()),
                ..LaunchAction::default()
            },
        ];
        assign_action_ids(&mut list);
        list
    }

    fn usual(list: &[LaunchAction]) -> Vec<&str> {
        let usual = list.iter().filter(|a| a.is_primary);
        usual.map(|a| a.id.as_str()).collect()
    }

    #[test]
    fn one_option_is_always_the_usual_one() {
        let two = apply(list(), Change::Usual("editor".into())).unwrap();
        assert_eq!(usual(&two), ["editor"]);
        let one = apply(two, Change::Remove("editor".into())).unwrap();
        assert_eq!(usual(&one), ["play"]);
        assert!(apply(one, Change::Remove("play".into())).is_err());
    }

    #[test]
    fn a_change_keeps_what_it_does_not_touch() {
        let moved = apply(list(), Change::Move("editor".into(), true)).unwrap();
        assert_eq!(moved[0].branch.as_deref(), Some("beta"));
        assert!(moved[0].pending);
        assert_eq!(usual(&moved), ["play"]);
        let top = apply(moved.clone(), Change::Move("editor".into(), true)).unwrap();
        assert_eq!(top, moved);
    }

    #[test]
    fn a_new_option_gets_an_id_of_its_own() {
        let same = LaunchAction {
            name: "Play".into(),
            executable: "other.exe".into(),
            ..LaunchAction::default()
        };
        let three = apply(list(), Change::Put(Box::new(same))).unwrap();
        assert_eq!(three[2].id, "play-2");
        assert!(apply(three, Change::Usual("nothing".into())).is_err());
    }
}
