//! What Ctrl+K offers: games, pages, settings, actions and themes.

use std::rc::Rc;

use rune::Icon;

use super::{log, memo, patch};
use crate::areas::Section;
use crate::icons;
use crate::live::Run;
use crate::logic::routes::DrawerTab;
use crate::logic::search::fuzzy_match;
use crate::logic::theme::LapisThemePreset;
use crate::state::{Page, State};

const RECENT: usize = 5;
const GAMES: usize = 8;

#[derive(Clone, Copy, PartialEq)]
pub enum Command {
    Open(usize),
    Play(usize),
    Stop(usize),
    Install(usize),
    Page(Page),
    Installed,
    Section(Section),
    Activity(DrawerTab),
    Sync,
    Refresh,
    Contrast,
    Motion,
    NextTheme,
    Theme(LapisThemePreset),
    Steamless(usize),
}

#[derive(Clone)]
pub struct Entry {
    pub group: &'static str,
    pub label: String,
    /// What choosing it does, in a word.
    pub tag: &'static str,
    pub glyph: &'static Icon,
    /// Which characters of the label were typed.
    pub marks: Vec<usize>,
    pub command: Command,
}

#[derive(PartialEq)]
pub struct Key {
    text: String,
    turn: u64,
    games: usize,
    runs: usize,
    theme: String,
    chosen: Option<String>,
}

const PAGES: [(&str, &Icon, Command); 11] = [
    ("Home", &icons::HOME, Command::Page(Page::Home)),
    ("Library", &icons::LIBRARY, Command::Page(Page::Library)),
    ("Installed games", &icons::DRIVE, Command::Installed),
    ("Discover", &icons::DISCOVER, Command::Page(Page::Discover)),
    ("Saves", &icons::SAVE, Command::Page(Page::Saves)),
    (
        "Stats & Playtime",
        &icons::STATS,
        Command::Page(Page::Stats),
    ),
    (
        "Extensions",
        &icons::EXTENSIONS,
        Command::Page(Page::Extensions),
    ),
    (
        "Downloads",
        &icons::DOWNLOAD,
        Command::Page(Page::Transfers),
    ),
    ("Add a game", &icons::ADD, Command::Page(Page::Add)),
    ("Settings", &icons::SETTINGS, Command::Page(Page::Settings)),
    (
        "Activity: recent saves",
        &icons::SAVE,
        Command::Activity(DrawerTab::Saves),
    ),
];

const ACTIONS: [(&str, &Icon, Command); 7] = [
    ("Sync now", &icons::CLOUD_SYNC, Command::Sync),
    (
        "Show downloads under way",
        &icons::DOWNLOAD,
        Command::Activity(DrawerTab::Transfers),
    ),
    (
        "Show the log",
        &icons::ACTIVITY,
        Command::Activity(DrawerTab::Logs),
    ),
    ("Read the library again", &icons::REFRESH, Command::Refresh),
    ("Switch high contrast", &icons::PAINT, Command::Contrast),
    ("Switch reduced motion", &icons::PAUSE, Command::Motion),
    ("Next theme", &icons::PAINT, Command::NextTheme),
];

/// The characters of `label` that `text` asks for, and how well they fit.
fn fit(text: &str, label: &str) -> Option<(i32, Vec<usize>)> {
    let (mut score, mut marks) = (0, Vec::new());
    for word in text.split_whitespace() {
        let (found, at) = fuzzy_match(word, label).filter(|(score, _)| *score > 0)?;
        score += found;
        marks.extend(at);
    }
    marks.sort_unstable();
    marks.dedup();
    Some((score, marks))
}

/// The game Steamless is offered for: the first chosen one, or else the first installed.
fn steamless_target(s: &State) -> Option<usize> {
    let installed = |i: &usize| s.games[*i].installed && s.entity(*i).is_some();
    let chosen = |i: &usize| s.areas.library.selected.contains(s.games[*i].record());
    let mut all = 0..s.games.len();
    all.clone()
        .find(|i| installed(i) && chosen(i))
        .or_else(|| all.find(installed))
}

fn build(s: &State, text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut add = |group, label: String, tag, glyph, command| {
        if let Some((_, marks)) = fit(text, &label) {
            entries.push(Entry {
                group,
                label,
                tag,
                glyph,
                marks,
                command,
            });
        }
    };
    let index = memo::index(s);
    let visible = |i: &usize| index.facts.get(*i).is_some_and(|f| !f.hidden);
    if text.is_empty() {
        // The library arrives most recently played first.
        let recent = (0..s.games.len())
            .filter(visible)
            .filter(|&i| s.games[i].days_ago.is_some());
        for i in recent.take(RECENT) {
            let title = s.games[i].title.clone();
            add(
                "Recent games",
                title,
                "Open",
                &icons::CONTROLLER,
                Command::Open(i),
            );
        }
    } else {
        // A hidden game is found when it is asked for by name.
        let mut found: Vec<(i32, usize)> = (0..s.games.len())
            .filter_map(|i| Some((fit(text, &s.games[i].title)?.0, i)))
            .collect();
        found.sort_by_key(|(score, i)| (std::cmp::Reverse(*score), *i));
        for (_, i) in found.iter().take(GAMES) {
            let title = s.games[*i].title.clone();
            add(
                "Games",
                title,
                "Open",
                &icons::CONTROLLER,
                Command::Open(*i),
            );
        }
        // One action each for the best two, so that games are not pushed out of sight.
        for (_, i) in found.iter().take(2) {
            let game = &s.games[*i];
            let (verb, tag, glyph, command) = match s.run(game) {
                Some(Run::Running) => ("Stop", "Stop", &icons::STOP, Command::Stop(*i)),
                Some(_) => continue,
                None if s.job(game).is_some() => continue,
                None if game.installed => ("Play", "Play", &icons::PLAY, Command::Play(*i)),
                None => ("Install", "Install", &icons::DOWNLOAD, Command::Install(*i)),
            };
            add(
                "Games",
                format!("{verb} {}", game.title),
                tag,
                glyph,
                command,
            );
        }
    }
    for (label, glyph, command) in PAGES {
        add("Go to", label.into(), "Page", glyph, command);
    }
    for (label, glyph, command) in ACTIONS {
        add("Actions", label.into(), "Do", glyph, command);
    }
    if let Some(i) = steamless_target(s) {
        let label = format!("Run Steamless on {}", s.games[i].title);
        add("Actions", label, "Do", &icons::MOD, Command::Steamless(i));
    }
    for (section, name) in Section::ALL {
        let label = format!("Settings: {name}");
        add(
            "Settings",
            label,
            "Open",
            &icons::SETTINGS,
            Command::Section(section),
        );
    }
    for preset in LapisThemePreset::ALL {
        let on = *preset == s.ui.preset();
        let label = format!("Theme: {}", preset.label());
        let tag = if on { "In use" } else { "Wear" };
        add("Themes", label, tag, &icons::PAINT, Command::Theme(*preset));
    }
    entries
}

/// The entries for what is typed, kept until it or the library changes.
pub fn entries(s: &State) -> Rc<[Entry]> {
    let memo = &s.areas.library.memo;
    let key = Key {
        text: s.palette_query.text.trim().to_string(),
        turn: memo.turn(),
        games: s.games.len(),
        runs: s.live.runs.len() * 1000 + s.live.jobs.len(),
        theme: s.ui.theme_preset.clone(),
        chosen: s.areas.library.selected.first().cloned(),
    };
    if let Some((old, entries)) = memo.palette.borrow().as_ref()
        && *old == key
    {
        return entries.clone();
    }
    let entries: Rc<[Entry]> = build(s, &key.text).into();
    *memo.palette.borrow_mut() = Some((key, entries.clone()));
    entries
}

pub fn run(s: &mut State, command: Command) {
    s.palette_open = false;
    match command {
        Command::Open(i) => s.open(i, "palette"),
        Command::Play(i) => s.play(i),
        Command::Stop(i) => s.stop(i),
        Command::Install(i) => s.ask_install(i),
        Command::Page(Page::Library) => s.open_library(false),
        Command::Page(page) => s.visit(page),
        Command::Installed => s.open_library(true),
        Command::Section(section) => {
            s.go(Page::Settings);
            section.enter(s);
        }
        Command::Activity(tab) => log::open(s, tab),
        Command::Sync => sync(s),
        Command::Refresh => {
            super::reread(s);
            s.reload_library();
            s.toast("Reading the library again", "");
        }
        Command::Contrast => {
            s.ui.high_contrast = !s.ui.high_contrast;
            s.save_ui();
        }
        Command::Motion => {
            s.ui.reduce_motion = !s.ui.reduce_motion;
            s.save_ui();
        }
        Command::NextTheme => {
            let all = LapisThemePreset::ALL;
            let at = all.iter().position(|p| *p == s.ui.preset()).unwrap_or(0);
            wear(s, all[(at + 1) % all.len()]);
        }
        Command::Theme(preset) => wear(s, preset),
        Command::Steamless(i) => {
            if let Some(record) = s.games.get(i).map(|g| g.record().to_string()) {
                patch::open(s, vec![record]);
            }
        }
    }
}

fn wear(s: &mut State, preset: LapisThemePreset) {
    s.ui.set_preset(preset);
    s.save_ui();
}

fn sync(s: &mut State) {
    s.toast("Syncing", "With every remote that is set up");
    s.ask(
        |backend| async move { backend.sync_now(None).await },
        |s, answer| match answer {
            Ok(report) if report.remotes.is_empty() => {
                s.toast_bad(
                    "Nothing to sync with",
                    "Add a remote in Settings, under Sync & servers",
                );
            }
            Ok(report) => match report.remotes.into_iter().find_map(|r| r.error) {
                Some(error) => s.toast_bad("Sync did not finish everywhere", error.message),
                None => s.toast("Sync finished", ""),
            },
            Err(why) => s.toast_bad("Sync did not finish", why),
        },
    );
}
