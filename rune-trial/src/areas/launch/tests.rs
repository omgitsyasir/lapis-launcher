use std::sync::Arc;
use std::time::{Duration, Instant};

use lapis_domain::{ConfigPathRule, LaunchAction, SavePathRule, ScriptHook, ScriptShell};
use lapis_engine::Hook;

use super::action_list::Change;
use super::rules::Rule;
use super::*;
use crate::engine::Engine;
use crate::live::{PlayAs, Run};
use crate::state::{Page, State, Tab};

/// The made-up library with its engine and the first real game of it on the page.
fn opened(title: &str, tab: Tab) -> (State, usize) {
    let mut s = State {
        games: crate::data::mock_games().unwrap(),
        ..State::default()
    };
    s.prefs.hud = false;
    s.live.engine = Some(Engine::mock(Arc::new(|| {})).unwrap());
    until(&mut s, |s| !s.entities.is_empty());
    let record = s.entities.values().find(|g| g.title == title).unwrap().id;
    let record = record.to_string();
    let index = s.games.iter().position(|g| g.record() == record).unwrap();
    s.page = Page::Game(index);
    s.show_tab(index, tab);
    (s, index)
}

fn until(s: &mut State, done: impl Fn(&State) -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done(s) {
        assert!(Instant::now() < end, "it never happened");
        s.take_news();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn idle(s: &mut State) {
    until(s, |s| s.areas.launch.busy.is_empty());
}

fn bad(s: &State) -> bool {
    s.live.notice.as_ref().is_some_and(|n| n.bad)
}

#[test]
fn play_only_asks_when_told_to() {
    let (mut s, game) = opened("Celeste", Tab::Launch);
    s.ui.ask_launch_games.clear();
    s.play(game);
    assert!(s.dialog.is_none());
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running));
    s.stop(game);
    until(&mut s, |s| s.run(&s.games[game]).is_none());

    let record = s.games[game].record().to_string();
    s.ui.ask_launch_games.push(record);
    s.play(game);
    assert!(s.dialog.is_some() && s.run(&s.games[game]).is_none());
    s.form.set("launch.how.args", "\"open");
    how::start(&mut s, None);
    assert!(
        s.run(&s.games[game]).is_none(),
        "a broken line starts nothing"
    );
    s.form.set("launch.how.args", "-windowed");
    how::start(&mut s, Some("editor".into()));
    assert!(s.dialog.is_none());
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running));
}

#[test]
fn a_private_run_can_be_paused_and_resumed() {
    let (mut s, game) = opened("Celeste", Tab::Launch);
    let how = PlayAs {
        private: true,
        ..PlayAs::default()
    };
    assert_eq!(how.clone().request().attributes["private"], "true");
    assert!(PlayAs::default().request().attributes.is_empty());
    s.play_as(game, how);
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running));
    s.suspend_or_resume(game);
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Paused));
    s.suspend_or_resume(game);
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running));
    s.suspend_or_resume(game);
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Paused));
    s.stop(game);
    until(&mut s, |s| s.run(&s.games[game]).is_none());
}

#[test]
fn launch_options_change_one_at_a_time() {
    let (mut s, game) = opened("Celeste", Tab::Launch);
    let before = s.entity(game).unwrap().actions.len();
    let fresh = LaunchAction {
        name: "Windowed".into(),
        executable: "Celeste.exe".into(),
        ..LaunchAction::default()
    };
    action_list::save(&mut s, Change::Put(Box::new(fresh)), |_| {});
    idle(&mut s);
    let now = &s.entity(game).unwrap().actions;
    assert_eq!(now.len(), before + 1);
    assert_eq!(now.iter().filter(|a| a.is_primary).count(), 1);
    action_list::save(&mut s, Change::Remove("nothing".into()), |_| {});
    idle(&mut s);
    assert!(bad(&s));
    assert_eq!(s.entity(game).unwrap().actions.len(), before + 1);
}

#[test]
fn options_of_another_device_wait_for_a_yes() {
    let (mut s, _) = opened("Cave Story+", Tab::Launch);
    let some = |s: &State, n: usize| s.areas.launch.game.pending.ready().map(Vec::len) == Some(n);
    until(&mut s, |s| some(s, 1));
    let id = s.areas.launch.game.id.unwrap();
    let item = s.areas.launch.game.pending.ready().unwrap()[0]
        .action_id
        .clone();
    pending::answer(&mut s, id, vec![item], true);
    until(&mut s, |s| some(s, 0));
}

#[test]
fn rules_are_added_once_and_taken_out() {
    let (mut s, game) = opened("Celeste", Tab::Saves);
    let rule = Rule::Save(SavePathRule::file("%APPDATA%/One", vec![]));
    let config = Rule::Config(ConfigPathRule {
        path: "{InstallDir}/one.ini".into(),
        snapshot: true,
    });
    let before = s.entity(game).unwrap().save_paths.len();
    rules::save(&mut s, None, Some(rule.clone()), |_| {});
    idle(&mut s);
    rules::save(&mut s, None, Some(rule.clone()), |_| {});
    idle(&mut s);
    assert!(bad(&s), "the same rule twice is refused");
    rules::save(&mut s, None, Some(config.clone()), |_| {});
    idle(&mut s);
    let now = s.entity(game).unwrap();
    assert_eq!(now.save_paths.len(), before + 1);
    assert!(config.is_in(now) && rule.is_in(now));
    rules::save(&mut s, Some(rule.clone()), None, |_| {});
    idle(&mut s);
    assert!(!rule.is_in(s.entity(game).unwrap()));
}

#[test]
fn nothing_is_restored_while_the_game_runs() {
    let (mut s, game) = opened("Celeste", Tab::Saves);
    until(&mut s, |s| s.areas.launch.game.history.ready().is_some());
    let save = s.areas.launch.game.history.ready().unwrap()[0].clone();
    s.play_as(game, PlayAs::default());
    until(&mut s, |s| s.run(&s.games[game]) == Some(Run::Running));
    restore::ask(&mut s, save.clone());
    assert!(s.dialog.is_none() && bad(&s));
    // Also when the window has not heard of the run.
    s.live.notice = None;
    let id = s.areas.launch.game.id.unwrap();
    restore::restore(&mut s, id, save.id);
    idle(&mut s);
    assert!(bad(&s));
}

#[test]
fn a_restore_asks_and_keeps_what_was_there() {
    let (mut s, _) = opened("Celeste", Tab::Saves);
    until(&mut s, |s| s.areas.launch.game.history.ready().is_some());
    let saves = |s: &State| s.areas.launch.game.history.ready().map_or(0, Vec::len);
    let before = saves(&s);
    let save = s.areas.launch.game.history.ready().unwrap()[0].clone();
    restore::ask(&mut s, save);
    assert!(s.dialog.is_some());
    s.answer_yes();
    idle(&mut s);
    until(&mut s, |s| saves(s) > before);
    assert!(!bad(&s));
}

#[test]
fn a_save_of_another_device_is_brought_here() {
    let (mut s, _) = opened("Hollow Knight", Tab::Saves);
    let far = |s: &State| {
        let saves = s.areas.launch.game.history.ready()?;
        Some(saves.iter().find(|x| x.id == "save-hk-deck")?.remote)
    };
    until(&mut s, |s| far(s) == Some(true));
    restore::fetch(&mut s, "save-hk-deck".into());
    until(&mut s, |s| far(s) == Some(false));
}

#[test]
fn a_script_change_leaves_the_others_and_the_switch() {
    let (mut s, _) = opened("Celeste", Tab::Launch);
    until(&mut s, |s| s.areas.launch.scripts.ready().is_some());
    let on = s.areas.launch.scripts.ready().unwrap().enabled;
    let script = ScriptHook::inline("echo hi", ScriptShell::Sh);
    let kept = script.clone();
    hooks::save(&mut s, None, Hook::PreLaunch, Some(script.clone()), |_| {});
    idle(&mut s);
    hooks::save(&mut s, None, Hook::PostExit, Some(script.clone()), |_| {});
    idle(&mut s);
    hooks::save(&mut s, None, Hook::PostExit, None, |_| {});
    idle(&mut s);
    until(&mut s, |s| {
        let now = s.areas.launch.scripts.ready();
        now.is_some_and(|now| now.global.pre_launch.as_ref() == Some(&kept))
    });
    let now = s.areas.launch.scripts.ready().unwrap();
    assert!(now.global.post_exit.is_none() && now.enabled == on);
    hooks::test(&mut s, None, Hook::PreLaunch, script);
    idle(&mut s);
    let tests = &s.areas.launch.hook_tests;
    assert!(
        tests
            .values()
            .all(|t| t.as_ref().is_ok_and(|r| r.exit_code == Some(0)))
    );
    assert_eq!(tests.len(), 1);
}

#[test]
fn the_saves_page_puts_conflicts_first() {
    let (mut s, _) = opened("Celeste", Tab::Saves);
    s.visit(Page::Saves);
    until(&mut s, |s| {
        s.areas.launch.busy.is_empty() && saves_page::first(s).is_some()
    });
    assert_eq!(saves_page::first(&s), Some(("Hollow Knight".into(), true)));
}

#[test]
fn an_answer_for_another_game_is_dropped() {
    let (mut s, _) = opened("Celeste", Tab::Saves);
    s.areas.launch.game.id = Some(Uuid::nil());
    std::thread::sleep(Duration::from_millis(200));
    s.take_news();
    assert!(s.areas.launch.game.history.ready().is_none());
}

#[test]
fn unlocked_achievements_come_first() {
    let (mut s, _) = opened("Celeste", Tab::Achievements);
    s.read_records();
    until(&mut s, |s| !s.records.achievements.is_empty());
    assert_eq!(s.records.unlocked(), 2);
    assert!(s.records.achievements[0].unlocked);
    assert!(!s.records.achievements[2].unlocked);
}
