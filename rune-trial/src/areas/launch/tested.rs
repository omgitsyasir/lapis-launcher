//! Trying a rule on this PC without changing anything.

use std::path::PathBuf;

use lapis_engine::EngineError;
use lapis_launcher_core::Backend;
use rune::{El, col, text};
use uuid::Uuid;

use super::rules::Rule;
use super::{load, shared::*, tree};
use crate::state::State;
use crate::theme::*;

/// How many of the files are named.
const NAMED: usize = 6;

#[derive(Debug, Default, PartialEq)]
pub struct Tested {
    /// What was found, in a sentence.
    pub found: String,
    pub good: bool,
    pub named: Vec<PathBuf>,
    pub files: usize,
}

impl Tested {
    fn files(paths: Vec<PathBuf>, bytes: u64) -> Self {
        let found = match paths.len() {
            0 => "No file on this PC matches right now.".into(),
            n => format!("Finds {}, {} in all.", count(n, "file"), size(bytes)),
        };
        Self {
            found,
            good: !paths.is_empty(),
            files: paths.len(),
            named: paths.into_iter().take(NAMED).collect(),
        }
    }
}

pub async fn test(backend: Backend, id: Uuid, rule: Rule) -> Result<Tested, EngineError> {
    match rule {
        Rule::Config(rule) => {
            let test = backend.test_config_path(id, rule).await?;
            Ok(Tested::files(test.matched_files, test.total_bytes))
        }
        Rule::Save(rule) => {
            let Some(root) = tree::resolve(&backend, id, &rule).await? else {
                return Ok(Tested::files(Vec::new(), 0));
            };
            let files = load::off(move || tree::files(&root)).await?;
            let bytes = files.iter().map(|(_, bytes)| bytes).sum();
            let paths = files.into_iter().map(|(path, _)| path).collect();
            Ok(Tested::files(paths, bytes))
        }
        Rule::Achievement(rule) => {
            let test = backend.test_achievement_source(id, rule).await?;
            let mut tested = Tested::files(test.matched_files, 0);
            if let Some(error) = test.error {
                tested.good = false;
                tested.found = format!("The files could not be read: {}", error.message);
            } else if tested.good {
                tested.found = format!(
                    "Reads {} in {}; {} unlocked.",
                    count(test.parsed as usize, "achievement"),
                    count(tested.files, "file"),
                    test.unlocked
                );
            }
            Ok(tested)
        }
    }
}

/// Tests a rule and shows the outcome at the row `key`.
pub fn start(s: &mut State, key: String, rule: Rule) {
    let Some(id) = s.areas.launch.game.id else {
        return;
    };
    let page = &mut s.areas.launch.game;
    page.tested.insert(key.clone(), Loaded::Waiting);
    s.ask(
        move |b| test(b, id, rule),
        move |s, answer| {
            if s.areas.launch.game.id == Some(id) {
                s.areas.launch.game.tested.insert(key, answer.into());
            }
        },
    );
}

pub fn view(s: &State, key: &str) -> Option<El> {
    let tested = s.areas.launch.game.tested.get(key)?;
    Some(tested.view("Testing…", |tested| {
        let tint = if tested.good { green() } else { amber() };
        let mut list = col().w_full().gap(4.0).child(
            text(tested.found.clone())
                .font(LABEL.lh(17.0))
                .color(tint)
                .wrap(),
        );
        for path in &tested.named {
            let path = text(path.display().to_string());
            list = list.child(path.font(LABEL).color(muted()).truncate());
        }
        let more = tested.files.saturating_sub(tested.named.len());
        if more > 0 {
            list = list.child(text(format!("and {more} more")).font(LABEL).color(muted()));
        }
        list
    }))
}
