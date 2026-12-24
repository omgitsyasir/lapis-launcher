//! Rules found for a game in what other players know and in its own folder. None is added
//! without a press.

use std::path::PathBuf;

use lapis_domain::ConfigPathRule;
use lapis_engine::{
    EngineError, RuleSuggestions, SaveSuggestions, SuggestedKind, SuggestionProvider,
};
use lapis_launcher_core::Backend;
use rune::{El, ScrollSpec, col, el, row, text};
use uuid::Uuid;

use super::rules::{self, Rule};
use super::{shared::*, tested};
use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::views::controls::{button, dialog_card, note};

#[derive(Debug, Default)]
pub struct Suggestion {
    /// `None` for a remark without a rule.
    pub rule: Option<Rule>,
    pub why: String,
    pub place: Option<PathBuf>,
    pub exists: bool,
}

fn remark(why: String) -> Suggestion {
    Suggestion {
        why,
        ..Suggestion::default()
    }
}

fn known(found: SaveSuggestions) -> Vec<Suggestion> {
    let mut list = Vec::new();
    for item in found.rules {
        let provider = match item.provider {
            SuggestionProvider::Pcgamingwiki => "PCGamingWiki",
            SuggestionProvider::Ludusavi => "Ludusavi",
        };
        let why = match &item.skipped {
            Some(why) => format!("{provider} names {}, but {why}", item.template),
            None => format!("Known to {provider}"),
        };
        let rule = match item.kind {
            SuggestedKind::Save => item.rule.map(Rule::Save),
            SuggestedKind::Config => item.rule.map(|rule| {
                Rule::Config(ConfigPathRule {
                    path: rule.path,
                    snapshot: false,
                })
            }),
        };
        list.push(Suggestion {
            rule: rule.filter(|_| item.skipped.is_none()),
            why,
            place: item.resolved_path,
            exists: item.exists,
        });
    }
    let page = found
        .source
        .map(|w| format!("From the PCGamingWiki page “{}”.", w.page));
    let entry = found.manifest;
    let entry = entry.map(|m| format!("From the Ludusavi entry “{}”.", m.title));
    list.extend(page.into_iter().chain(entry).map(remark));
    list
}

fn in_folder(found: RuleSuggestions) -> Vec<Suggestion> {
    let saves = found.save_paths.into_iter();
    let saves = saves.map(|s| (Rule::Save(s.rule), s.reason));
    let configs = found.config_paths.into_iter();
    let configs = configs.map(|s| (Rule::Config(s.rule), s.reason));
    let sources = found.achievement_sources.into_iter();
    let sources = sources.map(|s| (Rule::Achievement(s.rule), s.reason));
    let rules = saves.chain(configs).chain(sources);
    let rules = rules.map(|(rule, why)| Suggestion {
        rule: Some(rule),
        why,
        ..Suggestion::default()
    });
    rules
        .chain(found.warnings.into_iter().map(remark))
        .collect()
}

/// Both sources; one that fails is told among the results of the other.
async fn find(backend: Backend, id: Uuid) -> Result<Vec<Suggestion>, EngineError> {
    let (web, folder) = (
        backend.suggest_save_paths(id).await,
        backend.suggest_rules(id).await,
    );
    let mut list: Vec<Suggestion> = Vec::new();
    let failed = |e: EngineError| vec![remark(format!("One source did not answer: {}", e.message))];
    let found = match (web, folder) {
        (Err(web), Err(_)) => return Err(web),
        (web, folder) => [
            web.map_or_else(failed, known),
            folder.map_or_else(failed, in_folder),
        ],
    };
    for item in found.into_iter().flatten() {
        let twice = item.rule.is_some() && list.iter().any(|seen| seen.rule == item.rule);
        if !twice {
            list.push(item);
        }
    }
    // What is on this PC first, remarks last.
    list.sort_by_key(|i| (i.rule.is_none(), !i.exists));
    Ok(list)
}

pub fn open(s: &mut State) {
    s.areas.launch.game.suggested = Some(Loaded::Waiting);
    read(s, find, |page, answer| page.suggested = Some(answer));
    s.show(dialog);
}

fn line(s: &State, place: usize, item: &Suggestion) -> El {
    let Some(rule) = item.rule.clone() else {
        return note(item.why.clone());
    };
    let key = format!("suggested-{place}");
    let game = s.areas.launch.game.id.map(|id| id.to_string());
    let game = game.and_then(|id| s.entities.get(&id));
    let mut detail = item.why.clone();
    if let Some(path) = &item.place {
        detail += &format!("\n{}", path.display());
    }
    let mut badges = vec![badge(rule.kind(), muted())];
    if item.exists {
        badges.push(badge("On this PC", green()));
    }
    let end = if game.is_some_and(|g| rule.is_in(g)) {
        badge("Added", green())
    } else if busy(s, "rules") {
        note("Working…")
    } else {
        let (test, at) = (rule.clone(), key.clone());
        let add = rule.clone();
        row()
            .gap(6.0)
            .child(
                button(&format!("{key}-test"), &icons::SEARCH, "Test")
                    .on_press(move |s: &mut State| tested::start(s, at.clone(), test.clone())),
            )
            .child(
                button(&format!("{key}-add"), &icons::ADD, "Add")
                    .on_press(move |s: &mut State| rules::save(s, None, Some(add.clone()), |_| {})),
            )
    };
    let title = row().w_full().flex_wrap().gap(8.0).center_y().child(
        text(rule.path().to_string())
            .font(STRONG)
            .color(ink())
            .wrap_anywhere()
            .shrink()
            .max_w_full(),
    );
    let title = badges
        .into_iter()
        .fold(title, |row, badge| row.child(badge));
    let mut whole = col().w_full().gap(6.0);
    whole = whole.child(entry(key.clone(), title, detail, end));
    if let Some(found) = tested::view(s, &key) {
        whole = whole.child(col().w_full().px(12.0).child(found));
    }
    whole
}

fn dialog(s: &State) -> El {
    let body = match &s.areas.launch.game.suggested {
        Some(found) => found.view(
            "Asking PCGamingWiki, Ludusavi and the game folder…",
            |found| {
                if found.is_empty() {
                    return note("Nothing is known about this game. Add a rule by hand.");
                }
                let list = col().w_full().gap(8.0);
                let lines = found.iter().enumerate();
                let list = lines.fold(list, |list, (at, item)| list.child(line(s, at, item)));
                el().w_full()
                    .h(400.0)
                    .scroll(ScrollSpec::default())
                    .child(list)
            },
        ),
        None => col(),
    };
    let done = button("suggest-done", &icons::CHECK, "Done")
        .h(38.0)
        .on_press(|s: &mut State| s.close_dialog());
    dialog_card("Where this game may keep its files", 720.0, body, done)
}
