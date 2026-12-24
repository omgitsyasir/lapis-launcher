//! What this area does when the engine says something.

use lapis_domain::ProcessorStatus;
use lapis_engine::{ConflictReason, EngineEvent, LaunchNotice, SyncEventState};
use uuid::Uuid;

use super::load;
use crate::live::Run;
use crate::state::{Page, State, Tab};

fn title(s: &State, id: Uuid) -> String {
    let known = s.entities.get(&id.to_string()).map(|g| g.title.clone());
    known.unwrap_or_else(|| "a game".into())
}

fn showing_saves(s: &State, id: Uuid) -> bool {
    let tab = matches!(s.page, Page::Game(_)) && s.tab == Tab::Saves;
    tab && s.areas.launch.game.id == Some(id)
}

fn run(s: &mut State, id: Uuid, now: Run) {
    if let Some(run) = s.live.runs.get_mut(&id.to_string()) {
        *run = now;
    }
}

pub fn hear(s: &mut State, event: &EngineEvent) {
    match event {
        EngineEvent::GameSuspended { game_id } => run(s, *game_id, Run::Paused),
        EngineEvent::GameResumed { game_id } => run(s, *game_id, Run::Running),
        EngineEvent::RunAttributesChanged {
            game_id,
            attributes,
            ..
        } if s.areas.launch.game.id == Some(*game_id) => {
            s.areas.launch.game.attributes = attributes.clone();
        }
        EngineEvent::ProcessorStarted { game_id, .. } => {
            s.areas.launch.processing.insert(*game_id);
        }
        EngineEvent::ProcessorFinished { game_id, record } => {
            s.areas.launch.processing.remove(game_id);
            if record.status == ProcessorStatus::Failed {
                let why = record.message.clone().unwrap_or_default();
                let game = title(s, *game_id);
                s.toast_bad(format!("The processor failed on {game}"), why);
            }
            if let Some(game) = s.entities.get_mut(&game_id.to_string()) {
                game.processor.status = record.status;
                game.processor.record = Some(record.clone());
            }
        }
        EngineEvent::SaveConflict {
            game_id, reason, ..
        } => {
            let detail = match reason {
                ConflictReason::ConflictCopy => {
                    "An interrupted restore was finished. What it replaced is in the save history."
                }
                ConflictReason::ChangedOutside => {
                    "They changed while Lapis was not watching. Both states are in the save history."
                }
                ConflictReason::Diverged => {
                    "The restored save replaced newer ones, which are kept in the save history."
                }
            };
            let game = title(s, *game_id);
            s.toast_bad(format!("Look at the saves of {game}"), detail);
            if showing_saves(s, *game_id) {
                load::history(s);
            }
        }
        EngineEvent::SaveFetchProgress {
            save_id,
            bytes_done,
            bytes_total,
            ..
        } => {
            let sizes = (*bytes_done, *bytes_total);
            s.areas.launch.fetching.insert(save_id.clone(), sizes);
        }
        EngineEvent::AchievementUnlocked {
            game_id, api_name, ..
        } => {
            if s.records.game.starts_with(&game_id.to_string()) {
                s.records.stale = true;
            }
            let id = *game_id;
            let name = api_name.clone();
            unlocked(s, id, name);
        }
        EngineEvent::SyncStateChanged {
            state: SyncEventState::Synced,
            ..
        } => synced(s),
        _ => {}
    }
}

/// Names the achievement that was just unlocked.
fn unlocked(s: &mut State, id: Uuid, api_name: String) {
    let known = s.entities.get(&id.to_string());
    let Some(canonical) = known.map(|g| g.canonical_id.to_string()) else {
        return;
    };
    let game = title(s, id);
    s.ask(
        move |b| async move { b.game_details(canonical).await },
        move |s, answer| {
            let list = answer.ok().flatten().map(|d| d.achievements);
            let mut list = list.unwrap_or_default().into_iter();
            let name = list.find(|a| a.id == api_name).map_or(api_name, |a| a.name);
            s.toast(format!("Achievement unlocked in {game}"), name);
        },
    );
}

/// Another device may have added saves or launch options.
fn synced(s: &mut State) {
    match s.page {
        Page::Saves => load::enter_saves(s),
        Page::Game(_) if s.tab == Tab::Saves => load::history(s),
        Page::Game(_) if s.tab == Tab::Launch => load::pending(s),
        _ => {}
    }
}

/// A run is over: its saves and what it unlocked are read again.
pub fn ended(s: &mut State, record: &str) {
    let id = Uuid::parse_str(record).ok();
    if id.is_some() && s.areas.launch.game.id == id {
        s.areas.launch.game.attributes.clear();
    }
    if id.is_some_and(|id| showing_saves(s, id)) {
        load::saves(s);
    } else if s.page == Page::Saves {
        load::enter_saves(s);
    }
}

/// What a launch did differently than asked, in words; `None` for what needs no telling.
fn words(notice: &LaunchNotice) -> Option<String> {
    Some(match notice {
        LaunchNotice::ScriptFailed {
            hook,
            timed_out,
            reason,
            ..
        } => {
            let what = if *timed_out { "ran too long" } else { "failed" };
            format!("Its {hook} script {what}: {reason}")
        }
        LaunchNotice::ProcessorSkipped { reason, .. } => {
            format!("It runs with its original executable: {reason}")
        }
        LaunchNotice::OverlayPrepareSkipped {
            extension_id,
            reason,
            ..
        } => format!("{extension_id} could not prepare its files: {reason}"),
        LaunchNotice::OverlayRemoved => {
            "The game is protected, so its overlay was left out.".into()
        }
        LaunchNotice::SkippedSaveRules => {
            "Some of its save paths cannot be used on this PC. Check them in its Saves tab.".into()
        }
        LaunchNotice::SkippedLinks => "Links among its saves are not backed up.".into(),
        LaunchNotice::SessionNotRecorded => "The playtime of this run may be lost.".into(),
        LaunchNotice::PrefixNotInitialised => {
            "This first run prepares its Windows folder; saves are kept from the next run on."
                .into()
        }
        LaunchNotice::ScriptsSkipped => {
            "Scripts are switched off, so its scripts did not run.".into()
        }
        _ => return None,
    })
}

/// Tells what went differently when a game started.
pub fn noticed(s: &mut State, record: &str, notices: &[LaunchNotice]) {
    let told: Vec<String> = notices.iter().filter_map(words).collect();
    if told.is_empty() {
        return;
    }
    let game = Uuid::parse_str(record).map_or_else(|_| "The game".into(), |id| title(s, id));
    s.toast_bad(format!("{game} started, but"), told.join(" "));
}
