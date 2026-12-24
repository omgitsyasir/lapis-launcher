//! Where a game keeps its saves, settings and unlocked achievements.

use lapis_domain::{AchievementSource, ConfigPathRule, Os, SavePathRule};
use lapis_engine::{EngineError, GameEntity};
use lapis_launcher_core::{Backend, engine_error};
use rune::{El, col, row, text};
use uuid::Uuid;

use super::{load, rule_edit, shared::*, suggest, tested};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, note};

#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    Save(SavePathRule),
    Config(ConfigPathRule),
    Achievement(AchievementSource),
}

impl Rule {
    pub fn path(&self) -> &str {
        match self {
            Rule::Save(rule) => &rule.path,
            Rule::Config(rule) => &rule.path,
            Rule::Achievement(rule) => &rule.path,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Rule::Save(_) => "Saves",
            Rule::Config(_) => "Settings",
            Rule::Achievement(_) => "Achievements",
        }
    }

    /// What it does beyond its path.
    pub fn detail(&self) -> String {
        match self {
            Rule::Save(rule) => {
                let mut parts = Vec::new();
                if !rule.os.is_empty() {
                    let names: Vec<_> = rule.os.iter().map(|os| os_name(*os)).collect();
                    parts.push(names.join(", "));
                }
                if rule.include.is_empty() {
                    parts.push("everything in the folder".into());
                } else {
                    let within = if rule.recursive {
                        ", also in subfolders"
                    } else {
                        ""
                    };
                    parts.push(format!("only {}{within}", rule.include.join(", ")));
                }
                parts.join("  ·  ")
            }
            Rule::Config(rule) if rule.snapshot => "kept together with the saves".into(),
            Rule::Config(_) => "only switched by config profiles".into(),
            Rule::Achievement(rule) => format!("format: {}", rule.format),
        }
    }

    pub fn is_in(&self, game: &GameEntity) -> bool {
        match self {
            Rule::Save(rule) => game.save_paths.contains(rule),
            Rule::Config(rule) => game.config_paths.contains(rule),
            Rule::Achievement(rule) => game.achievement_sources.contains(rule),
        }
    }
}

pub fn os_name(os: Os) -> &'static str {
    match os {
        Os::Windows => "Windows",
        Os::Linux => "Linux",
        Os::Macos => "macOS",
    }
}

/// Puts `new` where `old` was, at the end without an `old`, or takes `old` out.
fn swap<T: PartialEq>(
    mut list: Vec<T>,
    old: Option<&T>,
    new: Option<T>,
) -> Result<Vec<T>, EngineError> {
    let at = old.and_then(|old| list.iter().position(|item| item == old));
    if old.is_some() && at.is_none() {
        return Err(engine_error(
            "rules.changed",
            "This rule was changed somewhere else. Look at the list again.",
        ));
    }
    match (at, new) {
        (Some(at), Some(new)) => list[at] = new,
        (Some(at), None) => {
            list.remove(at);
        }
        (None, Some(new)) if list.contains(&new) => {
            return Err(engine_error(
                "rules.same",
                "The game has this rule already.",
            ));
        }
        (None, Some(new)) => list.push(new),
        (None, None) => {}
    }
    Ok(list)
}

/// Changes one rule in the game's newest record, so that no other rule is lost.
pub async fn change(
    backend: Backend,
    id: Uuid,
    old: Option<Rule>,
    new: Option<Rule>,
) -> Result<GameEntity, EngineError> {
    let game = load::game(&backend, id).await?;
    match (old, new) {
        (Some(Rule::Save(old)), Some(Rule::Save(new))) => {
            let list = swap(game.save_paths, Some(&old), Some(new))?;
            backend.set_game_save_paths(id, list).await
        }
        (Some(Rule::Config(old)), Some(Rule::Config(new))) => {
            let list = swap(game.config_paths, Some(&old), Some(new))?;
            backend.set_config_paths(id, list).await
        }
        (Some(Rule::Achievement(old)), Some(Rule::Achievement(new))) => {
            let list = swap(game.achievement_sources, Some(&old), Some(new))?;
            backend.set_achievement_sources(id, list).await
        }
        (None, Some(rule)) => match rule {
            Rule::Save(new) => {
                let list = swap(game.save_paths, None, Some(new))?;
                backend.set_game_save_paths(id, list).await
            }
            Rule::Config(new) => {
                let list = swap(game.config_paths, None, Some(new))?;
                backend.set_config_paths(id, list).await
            }
            Rule::Achievement(new) => {
                let list = swap(game.achievement_sources, None, Some(new))?;
                backend.set_achievement_sources(id, list).await
            }
        },
        (Some(rule), None) => match rule {
            Rule::Save(old) => {
                let list = swap(game.save_paths, Some(&old), None)?;
                backend.set_game_save_paths(id, list).await
            }
            Rule::Config(old) => {
                let list = swap(game.config_paths, Some(&old), None)?;
                backend.set_config_paths(id, list).await
            }
            Rule::Achievement(old) => {
                let list = swap(game.achievement_sources, Some(&old), None)?;
                backend.set_achievement_sources(id, list).await
            }
        },
        _ => Ok(game),
    }
}

pub fn save(
    s: &mut State,
    old: Option<Rule>,
    new: Option<Rule>,
    then: impl FnOnce(&mut State) + Send + 'static,
) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    act(
        s,
        "rules",
        "The rule was not changed",
        move |b| change(b, id, old, new),
        move |s, game| {
            keep(s, game);
            s.areas.launch.game.tested.clear();
            then(s);
            load::saves(s);
        },
    );
}

fn remove(s: &mut State, rule: Rule) {
    let what = match rule {
        Rule::Save(_) => "Saves there are no longer kept or sent to your other devices.",
        Rule::Config(_) => "Settings there are no longer kept or switched by profiles.",
        Rule::Achievement(_) => "Achievements are no longer read from there.",
    };
    s.confirm(
        "Remove this rule?",
        format!("{}\n\n{what} No file is deleted.", rule.path()),
        "Remove",
        true,
        move |s| {
            save(s, Some(rule), None, |s| {
                s.toast("Rule removed", "The files themselves are still there.");
            });
        },
    );
}

fn line(s: &State, key: String, rule: &Rule) -> El {
    let (test, edit, gone) = (rule.clone(), rule.clone(), rule.clone());
    let at = key.clone();
    let tools = row()
        .gap(6.0)
        .child(
            button(&format!("{key}-test"), &icons::SEARCH, "Test")
                .on_press(move |s: &mut State| tested::start(s, at.clone(), test.clone())),
        )
        .child(
            button(&format!("{key}-edit"), &icons::EDIT, "")
                .label("Edit this rule")
                .on_press(move |s: &mut State| rule_edit::open(s, Some(edit.clone()), &edit)),
        )
        .child(
            button(&format!("{key}-gone"), &icons::TRASH, "")
                .label("Remove this rule")
                .on_press(move |s: &mut State| remove(s, gone.clone())),
        );
    let title = text(rule.path().to_string()).font(STRONG).color(ink());
    let line = entry(key.clone(), title.wrap_anywhere(), rule.detail(), tools);
    match tested::view(s, &key) {
        Some(found) => col()
            .w_full()
            .gap(6.0)
            .child(line)
            .child(col().w_full().px(12.0).child(found)),
        None => line,
    }
}

fn group(s: &State, title: &str, empty: &str, fresh: Rule, rules: Vec<Rule>) -> El {
    let key = fresh.kind().to_lowercase();
    let mut group = col().w_full().gap(8.0).child(
        row()
            .w_full()
            .center_y()
            .child(text(title.to_string()).font(STRONG).color(ink()))
            .child(rune::spacer())
            .child(
                button(&format!("add-{key}"), &icons::ADD, "Add")
                    .on_press(move |s: &mut State| rule_edit::open(s, None, &fresh)),
            ),
    );
    if rules.is_empty() {
        group = group.child(note(empty));
    }
    for (place, rule) in rules.iter().enumerate() {
        group = group.child(line(s, format!("{key}-{place}"), rule));
    }
    group
}

pub fn card(s: &State, index: usize) -> El {
    let Some(game) = s.entity(index) else {
        return col();
    };
    let find =
        button("suggest", &icons::SEARCH, "Find for me").on_press(|s: &mut State| suggest::open(s));
    let saves = game.save_paths.iter().cloned().map(Rule::Save).collect();
    let configs = game.config_paths.iter().cloned().map(Rule::Config);
    let sources = game.achievement_sources.iter().cloned();
    super::shared::card(&icons::SAVE, "Where saves are", find)
        .gap(18.0)
        .child(group(
            s,
            "Saves",
            "Lapis does not know where this game saves, so it cannot keep its saves.",
            Rule::Save(SavePathRule::default()),
            saves,
        ))
        .child(group(
            s,
            "Settings files",
            "No settings files are named.",
            Rule::Config(ConfigPathRule {
                path: String::new(),
                snapshot: true,
            }),
            configs.collect(),
        ))
        .child(group(
            s,
            "Achievement files",
            "No file is read for unlocked achievements.",
            Rule::Achievement(AchievementSource {
                path: String::new(),
                format: String::new(),
            }),
            sources.map(Rule::Achievement).collect(),
        ))
}
